use std::sync::Arc;
use std::time::Duration;
use anyhow::{Context};
use futures::StreamExt;
use retina::client::{Credentials, PlayOptions, Session, SessionOptions, SetupOptions, TcpTransportOptions, Transport};
use retina::codec::{CodecItem, ParametersRef};
use tokio::sync::watch;
use tracing::{error, info};
use url::Url;
use crate::types::{SampleReceiver, SampleSender, VideoSample};


pub async fn init(urls: [&str; 2]) -> anyhow::Result<Vec<SampleReceiver>> {
    let mut receivers: Vec<SampleReceiver> = Vec::with_capacity(urls.len());

    for (idx, raw_url) in urls.iter().enumerate() {
        let parsed_url =
            Url::parse(raw_url).with_context(|| format!("Invalid URL: {}", raw_url))?;

        let (tx, rx) = watch::channel::<Option<VideoSample>>(None);
        receivers.push(rx);

        tokio::spawn(async move {
            run_stream_loop(idx, parsed_url, tx).await;
        });
    }

    Ok(receivers)
}

pub async fn run_stream_loop(stream_id: usize, url: Url, tx: SampleSender) {
    let mut backoff_secs = 1u64;

    loop {
        info!("Connecting to stream {}...", stream_id);
        match connect_and_pull(stream_id, url.clone(), &tx).await {
            Ok(()) => {
                info!("Successfully connected to stream {}!", stream_id);
                backoff_secs = 1;
            }
            Err(err) => {
                error!(
                    "Failed to connect to stream {}: {:#}，准备重连 {}s",
                    stream_id, err, backoff_secs
                );
            }
        }
        let _ = tx.send(None);
        tokio::time::sleep(Duration::from_secs(backoff_secs)).await;
        backoff_secs = (backoff_secs * 2).min(15);
    }
}
async fn connect_and_pull(stream_id: usize, url: Url, tx: &SampleSender) -> anyhow::Result<()> {
    let creds = Credentials {
        username: "admin".to_string(),
        password: "Password@12".to_string(),
    };

    let session_options = SessionOptions::default().session_group(Arc::new(retina::client::SessionGroup::default())).creds(Option::from(creds));
    let mut session = Session::describe(url, session_options).await.context("Describe failed")?;

    let video_stream_idx = session
        .streams()
        .iter()
        .position(|x| x.media() == "video")
        .context("SDP 中未找到视频流")?;

    if let Some(ParametersRef::Video(video_params)) =
        session.streams()[video_stream_idx].parameters()
    {
        info!(
            "[流 {}] 视频编码: {:?}, 尺寸: {:?}",
            stream_id,
            video_params.rfc6381_codec(),
            video_params.pixel_dimensions()
        );
    }

    session
        .setup(
            video_stream_idx,
            SetupOptions::default().transport(Transport::Tcp(TcpTransportOptions::default())),
        )
        .await
        .context("RTSP SETUP Failed")?;

    let mut demuxed = session
        .play(PlayOptions::default())
        .await
        .context("RTSP Play Failed")?
        .demuxed()
        .context("Demuxed Failed")?;

    loop {
        match tokio::time::timeout(Duration::from_secs(10), demuxed.next()).await {
            Ok(Some(Ok(CodecItem::VideoFrame(frame)))) => {
                let sample = VideoSample {
                    stream_id,
                    timestamp_90k: frame.timestamp().timestamp(),
                    is_keyframe: true,
                    payload: frame.data().to_vec(),
                };

                // info!("stream {} send frame ts={}", stream_id, sample.timestamp_90k);

                let _ = tx.send(Some(sample));
            }
            Ok(Some(Ok(_))) => {}
            Ok(Some(Err(e))) => {
                return Err(anyhow::anyhow!("解包错误：{}", e));
            }
            Ok(None) => {
                return Ok(());
            }
            Err(_) => return Err(anyhow::anyhow!("视频超时")),
        }
    }
}