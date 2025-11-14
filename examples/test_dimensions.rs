// Test for yuv420_to_rgba_with_dimensions
use yuv::{yuv420_to_rgba_with_dimensions, YuvPlanarImage, YuvRange, YuvStandardMatrix};

fn main() {
    // Simulate H.264 macroblock padding scenario:
    // Coded dimensions: 3344×2160 (with 4-pixel padding)
    // Visible dimensions: 3340×2160

    let coded_width = 3344u32;
    let visible_width = 3340u32;
    let height = 2160u32;

    let y_stride = 3392u32; // Padded stride
    let uv_stride = 1696u32; // Half of Y stride

    // Allocate YUV planes with coded dimensions
    let y_plane = vec![128u8; (y_stride * height) as usize];
    let u_plane = vec![128u8; (uv_stride * (height / 2)) as usize];
    let v_plane = vec![128u8; (uv_stride * (height / 2)) as usize];

    let planar_image = YuvPlanarImage {
        y_plane: &y_plane,
        y_stride,
        u_plane: &u_plane,
        u_stride: uv_stride,
        v_plane: &v_plane,
        v_stride: uv_stride,
        width: coded_width, // Coded width (with padding)
        height,
    };

    // Allocate RGBA buffer for visible dimensions only
    let rgba_stride = visible_width * 4;
    let mut rgba_data = vec![0u8; (rgba_stride * height) as usize];

    // This should work without DestinationSizeMismatch error
    let result = yuv420_to_rgba_with_dimensions(
        &planar_image,
        &mut rgba_data,
        rgba_stride,
        visible_width, // Output width (visible area)
        height,        // Output height
        YuvRange::Limited,
        YuvStandardMatrix::Bt709,
    );

    match result {
        Ok(_) => println!(
            "✓ Success! Converted {}×{} coded to {}×{} visible",
            coded_width, height, visible_width, height
        ),
        Err(e) => println!("✗ Error: {:?}", e),
    }

    // Verify the buffer size calculation
    let expected_size = rgba_stride * height;
    let actual_size = rgba_data.len();
    println!(
        "  Buffer size: expected={}, actual={}",
        expected_size, actual_size
    );

    // Test that we reject output dimensions larger than input
    let mut too_large_rgba = vec![0u8; (5000 * 4 * 3000) as usize];
    let result = yuv420_to_rgba_with_dimensions(
        &planar_image,
        &mut too_large_rgba,
        5000 * 4,
        5000, // Larger than coded width
        3000, // Larger than height
        YuvRange::Limited,
        YuvStandardMatrix::Bt709,
    );

    match result {
        Ok(_) => println!("✗ Should have rejected dimensions > input"),
        Err(e) => println!("✓ Correctly rejected oversized output: {:?}", e),
    }
}
