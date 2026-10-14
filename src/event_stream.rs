use crossterm::event::{Event, EventStream};
use futures::StreamExt;
use tokio::{
    sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel},
    task::JoinHandle,
};
use tokio_util::sync::CancellationToken;

pub struct PollableEventStream {
    receiver: UnboundedReceiver<Event>,
    cancel_token: CancellationToken,
    handle: JoinHandle<Option<()>>,
}

async fn run_stream(mut stream: EventStream, sender: UnboundedSender<Event>) {
    loop {
        if let Some(Ok(event)) = stream.next().await {
            let _ = sender.send(event);
        }
    }
}

impl PollableEventStream {
    pub fn new(stream: EventStream) -> Self {
        let (sender, receiver) = unbounded_channel::<Event>();
        let cancel_token = CancellationToken::new();
        let handle = tokio::spawn(
            cancel_token
                .clone()
                .run_until_cancelled_owned(run_stream(stream, sender)),
        );
        Self {
            receiver,
            cancel_token,
            handle,
        }
    }

    pub fn next(&mut self) -> Option<Event> {
        self.receiver.try_recv().ok()
    }
}
