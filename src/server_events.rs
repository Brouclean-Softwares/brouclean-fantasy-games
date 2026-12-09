use crate::AppState;
use axum::extract::State;
use axum::response::Sse;
use axum::response::sse::{Event, KeepAlive};
use futures_util::Stream;
use sqlx::postgres::PgListener;
use std::convert::Infallible;
use tokio::sync::broadcast;

#[derive(Clone, Debug)]
pub enum ServerEvent {
    BBGamesChanged,
}

pub async fn init_and_listen_server_events(state: &AppState) {
    let mut pg_listener = PgListener::connect_with(&state.db).await.unwrap();

    pg_listener.listen("bb_games_changed").await.unwrap();

    let server_event_sender = state.server_event_sender.clone();

    tokio::spawn(async move {
        loop {
            match pg_listener.recv().await {
                Ok(notification) => {
                    let event = match notification.channel() {
                        "bb_games_changed" => ServerEvent::BBGamesChanged,
                        _ => continue,
                    };

                    let _ = server_event_sender.send(event);
                }

                Err(error) => {
                    tracing::error!("Error on PostgreSQL LISTEN : {}", error);
                    break;
                }
            }
        }
    });
}

pub async fn server_events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let mut server_event_receiver = state.server_event_sender.subscribe();

    let stream = async_stream::stream! {
        loop {
            match server_event_receiver.recv().await {
                Ok(event) => {
                    let event_name = match event {
                        ServerEvent::BBGamesChanged => "bb_games_changed",
                    };

                    yield Ok(
                        Event::default()
                            .event(event_name)
                            .data("reload")
                    );
                }

                Err(broadcast::error::RecvError::Lagged(_)) => {
                    yield Ok(
                        Event::default()
                            .event("reload")
                            .data("reload")
                    );
                }

                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    };

    Sse::new(stream).keep_alive(KeepAlive::default())
}
