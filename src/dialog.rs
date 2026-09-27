use std::{matches, todo, vec};

use crate::{openai::{CreateResponseRequest, CreateResponseResponse, EasyInputMessage, Input::{self, EasyInput}, InputRole, OpenAICallError, OpenAIClient, ResponseOutputItem}, toolbox::Toolbox};


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogState {
    Input,
    Response,
    Tools,
}

pub enum DialogSendError {
    InvalidState { current_state: DialogState, expected_state: DialogState },
    OpenAICallError(OpenAICallError),
}


#[derive(Debug)]
pub struct Dialog {
    request: CreateResponseRequest,
    response: Option<CreateResponseResponse>,
    state: DialogState,
}

impl Dialog {
    pub fn new(model: &str, system_prompt: &str, toolbox: &Toolbox) -> Self {
        let mut request = CreateResponseRequest::new_empty(
            model.to_string(),
            vec![EasyInput(EasyInputMessage::new(system_prompt.to_string(), InputRole::System))]
        );
        for tool in toolbox.iter_tools() {
            request.add_tool(tool);
        }
        Self {
            request,
            response: None,
            state: DialogState::Input,
        }
    }

    pub fn extend(&mut self, text: &str) -> bool {
        if self.check_state(DialogState::Input).is_err() {
            return false;
        }
        self.request.input.push(
            EasyInput(EasyInputMessage::new(text.to_string(), InputRole::User))
        );
        true
    }

    fn check_state(&self, expected_state: DialogState) -> Result<(), DialogSendError> {
        if !(self.state == expected_state) {
            Err(DialogSendError::InvalidState { current_state: self.state, expected_state })
        }
        else {
            Ok(())
        }
    }

    pub async fn send(
        &mut self,
        client: &OpenAIClient,
    ) -> Result<CreateResponseResponse, DialogSendError> {
        self.check_state(DialogState::Input)?;
        self.state = DialogState::Response;
        let response = client.create_response(&self.request).await.map_err(DialogSendError::OpenAICallError)?;
        if response.has_tool_calls() {
            self.state = DialogState::Tools;
        }
        else {
            self.state = DialogState::Input;
        }
        self.response = Some(response);
        Ok(self.response.as_ref().expect("Response was just assigned and should be Some").clone())
    }

    pub async fn exec_tool_calls(
        &mut self,
        toolbox: &mut Toolbox,
    ) -> Result<(), DialogSendError> {
        self.check_state(DialogState::Tools)?;
        let response = self.response.take().expect("Response should be some if state is 'tools'");
        let prev_length = self.request.input.len();
        self.request.input.extend(toolbox.make_calls(response.get_tool_calls()).map(|tool_output| tool_output.into()));
        assert!(self.response.is_none());
        assert!(self.request.input.len() > prev_length);
        self.state = DialogState::Input;
        Ok(())
    }
}


