// use eframe::wgpu;
// use gpu_video::capabilities::{DeviceType, VideoAdapterInfo};
// use gpu_video::parameters::{VideoDeviceDescriptor, VideoInstanceDescriptor};
// use gpu_video::{VideoAdapterExt, VideoDevice, VideoDeviceExt, VideoInstance};
//
// pub fn create_integrated_gpu_video_device() -> anyhow::Result<(VideoDevice, VideoAdapterInfo)> {
//     let instance_desc = VideoInstanceDescriptor::default();
//     let instance = VideoInstance::new(&instance_desc)
//         .map_err(|e| anyhow::anyhow!("初始化 VideoInstance 失败: {e:?}"))?;
//
//     let mut fallback_adapter = None;
//
//     for adapter in instance
//         .iter_adapters()
//         .map_err(|e| anyhow::anyhow!("枚举视频适配器失败: {e:?}"))?
//     {
//         if !adapter.supports_decoding() {
//             continue;
//         }
//
//         let info = adapter.info().clone();
//         tracing::info!(
//             "发现可用解码适配器: {} | 类型: {:?} | 驱动: {} ({}) | API: {}",
//             info.name,
//             info.device_type,
//             info.driver_name,
//             info.driver_info,
//             info.api_version
//         );
//
//         if info.device_type == DeviceType::IntegratedGpu {
//             let device = adapter
//                 .create_device(&VideoDeviceDescriptor::default())
//                 .map_err(|e| anyhow::anyhow!("创建核显 VideoDevice 失败: {e:?}"))?;
//             return Ok((device, info));
//         }
//
//         if fallback_adapter.is_none() {
//             fallback_adapter = Some((adapter, info));
//         }
//     }
//
//     if let Some((adapter, info)) = fallback_adapter {
//         tracing::warn!(
//             "未找到核显（IntegratedGpu），回退使用 {:?}: {}",
//             info.device_type,
//             info.name
//         );
//         let device = adapter
//             .create_device(&VideoDeviceDescriptor::default())
//             .map_err(|e| anyhow::anyhow!("创建回退 VideoDevice 失败: {e:?}"))?;
//         return Ok((device, info));
//     }
//
//     anyhow::bail!("未找到任何支持视频解码的 VideoAdapter")
// }
//
// pub fn init_video_with_w_gpu() -> anyhow::Result<(wgpu::Device, wgpu::Queue, VideoDevice)> {
//     let instance = wgpu::Instance::default();
//     let adapters = pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
//
//     let mut fallback: Option<wgpu::Adapter> = None;
//
//     for adapter in adapters {
//         let Some(info) = adapter.video_adapter_info() else {
//             continue;
//         };
//
//         if !info.supports_decoding {
//             continue;
//         }
//
//         tracing::info!(
//             "候选视频适配器: {} | 类型: {:?} | 后端: {:?}",
//             info.name,
//             info.device_type,
//             adapter.get_info().backend
//         );
//
//         if info.device_type == DeviceType::IntegratedGpu {
//             let (w_gpu_device, w_gpu_queue) = adapter
//                 .request_device_with_video_support(&VideoDeviceDescriptor::default())
//                 .map_err(|e| anyhow::anyhow!("核显 request_device_with_video_support 失败: {e:?}"))?;
//             let video_device = w_gpu_device
//                 .video()
//                 .map_err(|e| anyhow::anyhow!("获取核显 VideoDevice 失败: {e:?}"))?;
//             return Ok((w_gpu_device, w_gpu_queue, video_device));
//         }
//
//         if fallback.is_none() {
//             fallback = Some(adapter);
//         }
//     }
//
//     if let Some(adapter) = fallback {
//         tracing::warn!("未找到支持解码的核显，回退使用: {}", adapter.get_info().name);
//         let (w_gpu_device, w_gpu_queue) = adapter
//             .request_device_with_video_support(&VideoDeviceDescriptor::default())
//             .map_err(|e| anyhow::anyhow!("回退 request_device_with_video_support 失败: {e:?}"))?;
//         let video_device = w_gpu_device
//             .video()
//             .map_err(|e| anyhow::anyhow!("获取回退 VideoDevice 失败: {e:?}"))?;
//         return Ok((w_gpu_device, w_gpu_queue, video_device));
//     }
//
//     anyhow::bail!("未找到任何支持视频解码的 w_gpu 适配器")
// }