use nokhwa::{
    pixel_format::RgbFormat,
    utils::{RequestedFormat, RequestedFormatType, CameraIndex},
    Camera,
};
use imageproc::{
    edges::canny,
};
use image::{ImageBuffer, Rgb, RgbImage, DynamicImage, imageops};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_ENGINE};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]
pub struct CameraFrame {
    pub data: String, // Base64 encoded image
    pub width: u32,
    pub height: u32,
    pub timestamp: u64,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ProcessingOptions {
    pub apply_edge_detection: bool,
    pub apply_blur: bool,
    pub apply_grayscale: bool,
    pub apply_sepia: bool,
    pub apply_invert: bool,
    pub brightness: f32,      // -100 to 100
    pub contrast: f32,        // -100 to 100
    pub resize_width: Option<u32>,
    pub resize_height: Option<u32>,
    pub jpeg_quality: u8,
}

impl Default for ProcessingOptions {
    fn default() -> Self {
        Self {
            apply_edge_detection: false,
            apply_blur: false,
            apply_grayscale: false,
            apply_sepia: false,
            apply_invert: false,
            brightness: 0.0,           // No brightness adjustment
            contrast: 0.0,             // No contrast adjustment
            resize_width: Some(1280),  // HD default for high quality
            resize_height: Some(720),
            jpeg_quality: 75,          // Better quality, M1 can handle it
        }
    }
}

pub struct CameraProcessor {
    camera: Arc<Mutex<Option<Camera>>>,
    is_running: Arc<Mutex<bool>>,
    // Cache for processed images to avoid reprocessing when only quality changes
    last_processed_image: Arc<Mutex<Option<DynamicImage>>>,
    last_processing_options: Arc<Mutex<Option<ProcessingOptions>>>,
}

impl CameraProcessor {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            camera: Arc::new(Mutex::new(None)),
            is_running: Arc::new(Mutex::new(false)),
            last_processed_image: Arc::new(Mutex::new(None)),
            last_processing_options: Arc::new(Mutex::new(None)),
        })
    }

    fn ensure_camera_initialized(&self) -> Result<(), Box<dyn std::error::Error>> {
        let mut camera_guard = self.camera.lock().unwrap();
        
        if camera_guard.is_none() {
            println!("Backend: Initializing camera...");
            
            // Create a RequestedFormat optimized for performance and stability
            let requested = RequestedFormat::new::<RgbFormat>(RequestedFormatType::AbsoluteHighestFrameRate);
            
            // Try to find and open the first available camera with retry logic
            let mut camera = match Camera::new(CameraIndex::Index(0), requested) {
                Ok(cam) => cam,
                Err(e) => {
                    println!("Backend: Failed to create camera: {}", e);
                    return Err(e.into());
                }
            };
            
            println!("Backend: Camera created, opening stream...");
            
            // Open stream with error handling
            match camera.open_stream() {
                Ok(_) => {
                    println!("Backend: Camera stream opened successfully!");
                    *camera_guard = Some(camera);
                },
                Err(e) => {
                    println!("Backend: Failed to open camera stream: {}", e);
                    return Err(e.into());
                }
            }
        } else {
            // Check if existing camera is still working
            if let Some(camera) = camera_guard.as_ref() {
                if !camera.is_stream_open() {
                    println!("Backend: Camera stream was closed, reinitializing...");
                    *camera_guard = None;
                    drop(camera_guard);
                    return self.ensure_camera_initialized(); // Recursive call to reinitialize
                }
            }
        }
        
        Ok(())
    }

    pub fn capture_frame(&self, options: &ProcessingOptions) -> Result<CameraFrame, Box<dyn std::error::Error>> {
        let start_time = std::time::Instant::now();
        
        // Ensure camera is initialized
        self.ensure_camera_initialized()?;
        let init_time = start_time.elapsed();
        
        let mut camera_guard = self.camera.lock().unwrap();
        let camera = camera_guard.as_mut().ok_or("Camera not initialized")?;

        // Capture a frame with better error handling
        let frame = match camera.frame() {
            Ok(frame) => frame,
            Err(e) => {
                println!("Backend: Camera frame capture failed: {}, attempting to reinitialize...", e);
                // Drop the camera and mark for reinitialization
                *camera_guard = None;
                drop(camera_guard);
                return Err(format!("Camera frame capture failed: {}", e).into());
            }
        };
        let capture_time = start_time.elapsed();
        
        let rgb_image = frame.decode_image::<RgbFormat>()?;
        let decode_time = start_time.elapsed();

        // Drop the camera lock as early as possible
        drop(camera_guard);

        // Process the frame (resize first, then effects)
        let processed_image = self.process_frame(rgb_image, options)?;
        let process_time = start_time.elapsed();
        
        // Optimized JPEG encoding with pre-allocated buffer size estimation
        let estimated_size = (processed_image.width() * processed_image.height() * 3 / 2) as usize;
        let mut jpeg_buffer = Vec::with_capacity(estimated_size);
        
        // Convert to RGB8 format for JPEG encoding
        let rgb_image = processed_image.to_rgb8();
        
        // Create JPEG encoder with quality setting
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(
            &mut jpeg_buffer, 
            options.jpeg_quality
        );
        
        encoder.encode(
            &rgb_image,
            rgb_image.width(),
            rgb_image.height(),
            image::ExtendedColorType::Rgb8,
        )?;
        let encode_time = start_time.elapsed();

        // Convert to base64
        let base64_data = BASE64_ENGINE.encode(&jpeg_buffer);
        let total_time = start_time.elapsed();
        
        // Performance logging with different thresholds
        let capture_duration = capture_time - init_time;
        
        if capture_duration.as_millis() > 100 {  // Log slow camera captures
            println!("Backend: SLOW CAMERA CAPTURE took {:?}", capture_duration);
        }
        
        if total_time.as_millis() > 200 {  // Only log very slow frames
            println!("Backend: VERY SLOW FRAME - Init: {:?}, Capture: {:?}, Decode: {:?}, Process: {:?}, Encode: {:?}, Total: {:?}", 
                    init_time, capture_duration, decode_time - capture_time, process_time - decode_time, encode_time - process_time, total_time);
        } else if total_time.as_millis() > 100 {  // Log moderately slow frames
            println!("Backend: Slow frame took {:?} total", total_time);
        }

        Ok(CameraFrame {
            data: format!("data:image/jpeg;base64,{}", base64_data),
            width: processed_image.width(),
            height: processed_image.height(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
        })
    }

    fn process_frame(&self, image: RgbImage, options: &ProcessingOptions) -> Result<DynamicImage, Box<dyn std::error::Error>> {
        let process_start = std::time::Instant::now();
        
        // Convert to DynamicImage for easier processing
        let mut dynamic_image = DynamicImage::ImageRgb8(image);

        // Resize first for better performance (this is the biggest performance gain)
        if let (Some(width), Some(height)) = (options.resize_width, options.resize_height) {
            // Use Nearest neighbor for maximum speed, or Triangle for good balance
            let filter = if width <= 320 { 
                imageops::FilterType::Nearest  // Fastest for small sizes
            } else { 
                imageops::FilterType::Triangle // Good balance for larger sizes
            };
            dynamic_image = dynamic_image.resize(width, height, filter);
        }

        // Count active filters to optimize processing (EXCLUDE quality from filter count)
        let mut active_filters = 0;
        if options.brightness.abs() > 20.0 { active_filters += 1; }  // Much higher threshold
        if options.contrast.abs() > 20.0 { active_filters += 1; }    // Much higher threshold
        if options.apply_grayscale { active_filters += 1; }
        if options.apply_sepia { active_filters += 1; }
        if options.apply_invert { active_filters += 1; }
        if options.apply_blur { active_filters += 1; }
        if options.apply_edge_detection { active_filters += 1; }

        // Skip heavy processing if too many filters active
        if active_filters > 2 {  // More conservative
            println!("Backend: Warning - {} filters active, may cause performance issues", active_filters);
        }

        // Apply brightness adjustment ONLY if very significant change (much higher threshold)
        if options.brightness.abs() > 20.0 {
            dynamic_image = self.apply_brightness(dynamic_image, options.brightness);
        }

        // Apply contrast adjustment ONLY if very significant change (much higher threshold)  
        if options.contrast.abs() > 20.0 {
            dynamic_image = self.apply_contrast(dynamic_image, options.contrast);
        }

        // Apply color filters (fast)
        if options.apply_grayscale {
            dynamic_image = DynamicImage::ImageLuma8(dynamic_image.to_luma8());
            dynamic_image = DynamicImage::ImageRgb8(dynamic_image.to_rgb8()); // Convert back to RGB
        }

        if options.apply_sepia {
            dynamic_image = self.apply_sepia(dynamic_image);
        }

        if options.apply_invert {
            dynamic_image.invert();
        }

        // Apply blur (expensive, severely limit to tiny images only)
        if options.apply_blur {
            if dynamic_image.width() * dynamic_image.height() > 160 * 120 {
                println!("Backend: Skipping blur on large image for performance ({}x{})", dynamic_image.width(), dynamic_image.height());
            } else {
                println!("Backend: Applying blur to small image ({}x{})", dynamic_image.width(), dynamic_image.height());
                dynamic_image = self.apply_blur(dynamic_image);
            }
        }

        // Apply edge detection if requested (very expensive, severely limited)
        if options.apply_edge_detection {
            if dynamic_image.width() * dynamic_image.height() > 160 * 120 {
                println!("Backend: Skipping edge detection on large image for performance ({}x{})", dynamic_image.width(), dynamic_image.height());
            } else {
                println!("Backend: Applying edge detection to small image ({}x{})", dynamic_image.width(), dynamic_image.height());
                dynamic_image = self.apply_edge_detection(dynamic_image)?;
            }
        }

        let process_time = process_start.elapsed();
        if process_time.as_millis() > 50 {
            println!("Backend: Filter processing took {:?} with {} filters", process_time, active_filters);
        }

        Ok(dynamic_image)
    }

    fn apply_edge_detection(&self, image: DynamicImage) -> Result<DynamicImage, Box<dyn std::error::Error>> {
        // Convert to grayscale for edge detection
        let gray_image = image.to_luma8();
        
        // Apply Canny edge detection
        let edges = canny(&gray_image, 50.0, 100.0);
        
        // Convert back to RGB (edges will be white on black background)
        let width = edges.width();
        let height = edges.height();
        let edge_rgb: RgbImage = ImageBuffer::from_fn(width, height, |x, y| {
            let pixel = edges.get_pixel(x, y)[0];
            Rgb([pixel, pixel, pixel])
        });

        Ok(DynamicImage::ImageRgb8(edge_rgb))
    }

    fn apply_brightness(&self, image: DynamicImage, brightness: f32) -> DynamicImage {
        // Convert brightness from -100..100 to an additive value
        let brightness_add = (brightness * 2.55) as i16; // Scale to 0-255 range
        
        let mut rgb_image = image.to_rgb8();
        
        // Much faster: modify pixels in place
        for pixel in rgb_image.pixels_mut() {
            pixel[0] = ((pixel[0] as i16 + brightness_add).min(255).max(0)) as u8;
            pixel[1] = ((pixel[1] as i16 + brightness_add).min(255).max(0)) as u8;
            pixel[2] = ((pixel[2] as i16 + brightness_add).min(255).max(0)) as u8;
        }
        
        DynamicImage::ImageRgb8(rgb_image)
    }

    fn apply_contrast(&self, image: DynamicImage, contrast: f32) -> DynamicImage {
        // Convert contrast from -100..100 to a factor
        let contrast_factor = (100.0 + contrast) / 100.0;
        
        let mut rgb_image = image.to_rgb8();
        
        // Much faster: modify pixels in place
        for pixel in rgb_image.pixels_mut() {
            pixel[0] = (((pixel[0] as f32 - 128.0) * contrast_factor + 128.0).min(255.0).max(0.0)) as u8;
            pixel[1] = (((pixel[1] as f32 - 128.0) * contrast_factor + 128.0).min(255.0).max(0.0)) as u8;
            pixel[2] = (((pixel[2] as f32 - 128.0) * contrast_factor + 128.0).min(255.0).max(0.0)) as u8;
        }
        
        DynamicImage::ImageRgb8(rgb_image)
    }

    fn apply_sepia(&self, image: DynamicImage) -> DynamicImage {
        let mut rgb_image = image.to_rgb8();
        
        // Much faster: modify pixels in place
        for pixel in rgb_image.pixels_mut() {
            let r = pixel[0] as f32;
            let g = pixel[1] as f32;
            let b = pixel[2] as f32;
            
            // Sepia formula
            pixel[0] = ((r * 0.393) + (g * 0.769) + (b * 0.189)).min(255.0) as u8;
            pixel[1] = ((r * 0.349) + (g * 0.686) + (b * 0.168)).min(255.0) as u8;
            pixel[2] = ((r * 0.272) + (g * 0.534) + (b * 0.131)).min(255.0) as u8;
        }
        
        DynamicImage::ImageRgb8(rgb_image)
    }

    fn apply_blur(&self, image: DynamicImage) -> DynamicImage {
        // Light blur for better performance - reduce blur amount for speed
        image.blur(1.0)  // Reduced from 2.0 to 1.0 for better performance
    }

    pub fn restart_camera(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("Backend: Restarting camera...");
        
        // Stop current camera
        if let Ok(mut camera_guard) = self.camera.lock() {
            if let Some(camera) = camera_guard.as_mut() {
                if camera.is_stream_open() {
                    let _ = camera.stop_stream();
                }
            }
            *camera_guard = None;
        }
        
        // Wait a moment for camera to be released
        std::thread::sleep(std::time::Duration::from_millis(100));
        
        // Reinitialize
        self.ensure_camera_initialized()
    }

    pub fn is_running(&self) -> bool {
        *self.is_running.lock().unwrap()
    }

    pub fn start(&self) {
        *self.is_running.lock().unwrap() = true;
        
        // Initialize camera if needed
        if let Err(e) = self.ensure_camera_initialized() {
            println!("Backend: Failed to initialize camera: {}", e);
        }
    }

    pub fn stop(&self) {
        *self.is_running.lock().unwrap() = false;
        
        // Close the camera stream properly
        if let Ok(mut camera_guard) = self.camera.lock() {
            if let Some(camera) = camera_guard.as_mut() {
                if camera.is_stream_open() {
                    match camera.stop_stream() {
                        Ok(_) => println!("Backend: Camera stream stopped successfully"),
                        Err(e) => println!("Backend: Error stopping camera stream: {}", e),
                    }
                }
            }
            // Clear the camera instance to force reinitialization next time
            *camera_guard = None;
        }
    }
}

// Singleton camera processor
static mut CAMERA_PROCESSOR: Option<CameraProcessor> = None;
static INIT: std::sync::Once = std::sync::Once::new();

pub fn get_camera_processor() -> Result<&'static CameraProcessor, Box<dyn std::error::Error>> {
    unsafe {
        INIT.call_once(|| {
            match CameraProcessor::new() {
                Ok(processor) => CAMERA_PROCESSOR = Some(processor),
                Err(e) => eprintln!("Failed to initialize camera: {}", e),
            }
        });
        
        #[allow(static_mut_refs)]
        CAMERA_PROCESSOR.as_ref()
            .ok_or_else(|| "Camera processor not initialized".into())
    }
}
