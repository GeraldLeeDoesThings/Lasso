use std::{unreachable, vec};

use ratatui::text::Line;
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    task::JoinHandle,
};
use tokio_util::sync::CancellationToken;

use crate::{
    openai::{
        CreateResponseRequest, CreateResponseResponse, EasyInputMessage, Input::EasyInput,
        InputRole, OpenAICallError, OpenAIClient,
    },
    toolbox::Toolbox,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogState {
    Input,
    Response,
    Tools,
}

pub enum DialogSendError {
    InvalidState {
        current_state: DialogState,
        expected_state: DialogState,
    },
    OpenAICallError(OpenAICallError),
}

pub struct DialogRunHandle {
    sender: UnboundedSender<String>,
    receiver: UnboundedReceiver<Line<'static>>,
    cancellation_token: CancellationToken,
    dialog_join_handle: JoinHandle<Option<()>>,
}

impl DialogRunHandle {
    pub fn send(&self, data: String) {
        self.sender.send(data);
    }

    pub fn receive(&mut self, buffer: &mut Vec<Line>) {
        while let Ok(message) = self.receiver.try_recv() {
            buffer.push(message);
        }
    }
}

impl Drop for DialogRunHandle {
    fn drop(&mut self) {
        self.cancellation_token.cancel();
    }
}

pub struct Dialog {
    request: CreateResponseRequest,
    response: Option<CreateResponseResponse>,
    state: DialogState,
    toolbox: Toolbox,
    client: OpenAIClient,
}

impl Dialog {
    pub fn new(model: &str, system_prompt: &str, toolbox: Toolbox, client: OpenAIClient) -> Self {
        let mut request = CreateResponseRequest::new_empty(
            model.to_string(),
            vec![EasyInput(EasyInputMessage::new(
                system_prompt.to_string(),
                InputRole::System,
            ))],
        );
        for tool in toolbox.iter_tools() {
            request.add_tool(tool);
        }
        Self {
            request,
            response: None,
            state: DialogState::Input,
            toolbox,
            client,
        }
    }

    pub fn extend(&mut self, text: &str) -> bool {
        if self.check_state(DialogState::Input).is_err() {
            return false;
        }
        self.request.input.push(EasyInput(EasyInputMessage::new(
            text.to_string(),
            InputRole::User,
        )));
        true
    }

    fn check_state(&self, expected_state: DialogState) -> Result<(), DialogSendError> {
        if !(self.state == expected_state) {
            Err(DialogSendError::InvalidState {
                current_state: self.state,
                expected_state,
            })
        } else {
            Ok(())
        }
    }

    pub async fn send(&mut self) -> Result<CreateResponseResponse, DialogSendError> {
        self.check_state(DialogState::Input)?;
        self.state = DialogState::Response;
        let response = self
            .client
            .create_response(&self.request)
            .await
            .map_err(DialogSendError::OpenAICallError)?;
        if response.has_tool_calls() {
            self.state = DialogState::Tools;
        } else {
            self.state = DialogState::Input;
        }
        self.response = Some(response);
        Ok(self
            .response
            .as_ref()
            .expect("Response was just assigned and should be Some")
            .clone())
    }

    pub async fn exec_tool_calls(&mut self) -> Result<(), DialogSendError> {
        self.check_state(DialogState::Tools)?;
        let response = self
            .response
            .take()
            .expect("Response should be some if state is 'tools'");
        let prev_length = self.request.input.len();
        self.request.input.extend(
            self.toolbox
                .make_calls(response.get_tool_calls())
                .map(|tool_output| tool_output.into()),
        );
        assert!(self.response.is_none());
        assert!(self.request.input.len() > prev_length);
        self.state = DialogState::Input;
        Ok(())
    }

    pub fn start(self) -> DialogRunHandle {
        let (input_sender, input_receiver) = unbounded_channel::<String>();
        let (output_sender, output_receiver) = unbounded_channel::<Line>();
        let cancellation_token = CancellationToken::new();
        DialogRunHandle {
            sender: input_sender,
            receiver: output_receiver,
            cancellation_token: cancellation_token.clone(),
            dialog_join_handle: tokio::spawn(self.run(
                cancellation_token,
                input_receiver,
                output_sender,
            )),
        }
    }

    async fn run(
        mut self,
        cancellation_token: CancellationToken,
        mut receiver: UnboundedReceiver<String>,
        sender: UnboundedSender<Line<'_>>,
    ) -> Option<()> {
        let mut message_buffer: Option<String> = None;
        loop {
            match &self.state {
                DialogState::Input => match message_buffer {
                    Some(ref message) => {
                        if self.extend(message) {
                            message_buffer.take();
                        }
                    }
                    None => {
                        let message = cancellation_token
                            .run_until_cancelled(receiver.recv())
                            .await
                            .flatten()?;
                        if !self.extend(&message) {
                            assert!(message_buffer.replace(message).is_none());
                        } else {
                            for response in self.send().await.ok()?.into_responses() {
                                sender.send(response).ok()?;
                            }
                        }
                    }
                },
                DialogState::Response => unreachable!("Impossible state!"),
                DialogState::Tools => {
                    self.exec_tool_calls().await.ok()?;
                }
            }
        }
    }
}
