use redis::aio::ConnectionManager;
use redis::streams::{StreamReadOptions, StreamReadReply};
use redis::AsyncCommands;
use sqlx::PgPool;

use crate::errors::ApiError;

pub async fn run_analytics_worker(
    db: PgPool,
    mut redis: ConnectionManager,
    stream: String,
) -> Result<(), ApiError> {
    let group = "qr_analytics_group";
    let consumer = "qr_analytics_consumer";

    let _: redis::RedisResult<()> = redis
        .xgroup_create_mkstream(&stream, group, "$" )
        .await;

    loop {
        let opts = StreamReadOptions::default()
            .group(group, consumer)
            .count(100)
            .block(2000);

        let events: redis::RedisResult<StreamReadReply> = redis
            .xread_options(&[&stream], &[">"], &opts)
            .await;

        let reply = match events {
            Ok(reply) => reply,
            Err(_) => continue,
        };

        for stream_key in reply.keys {
            for id in stream_key.ids {
                let mut code: Option<String> = None;
                let mut ip_hash: Option<String> = None;
                let mut user_agent: Option<String> = None;
                let mut referer: Option<String> = None;

                for (field, value) in id.map {
                    match field.as_str() {
                        "code" => code = redis::from_redis_value::<String>(&value).ok(),
                        "ip_hash" => ip_hash = redis::from_redis_value::<String>(&value).ok(),
                        "user_agent" => user_agent = redis::from_redis_value::<String>(&value).ok(),
                        "referer" => referer = redis::from_redis_value::<String>(&value).ok(),
                        _ => {}
                    }
                }

                if let Some(code) = code {
                    let _ = crate::db::insert_qr_event(
                        &db,
                        &code,
                        ip_hash.as_deref(),
                        user_agent.as_deref(),
                        referer.as_deref(),
                    )
                    .await;
                }

                let _: redis::RedisResult<()> = redis
                    .xack(&stream, group, &[id.id])
                    .await;
            }
        }
    }
}
