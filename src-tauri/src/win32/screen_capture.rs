//! One-shot desktop copy without creating a D3D device. The caller must hide its overlay first.
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, GetDC,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT,
    DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ, SRCCOPY,
};

struct ScreenDc(HDC);
impl Drop for ScreenDc {
    fn drop(&mut self) {
        // SAFETY: this DC was obtained with GetDC(None) on this thread.
        unsafe { ReleaseDC(None, self.0); }
    }
}
struct MemoryDc(HDC);
impl Drop for MemoryDc {
    fn drop(&mut self) {
        // SAFETY: owns exactly one compatible memory DC.
        let _ = unsafe { DeleteDC(self.0) };
    }
}
struct Bitmap(HBITMAP);
impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: the selection guard is dropped first, so the bitmap is no longer selected.
        let _ = unsafe { DeleteObject(self.0.into()) };
    }
}
struct Selection<'a>(&'a MemoryDc, HGDIOBJ);
impl Drop for Selection<'_> {
    fn drop(&mut self) {
        // SAFETY: the memory DC and its original object remain live for the guard's lifetime.
        unsafe { SelectObject(self.0.0, self.1); }
    }
}

pub(crate) fn opaque_rgba(bytes: &mut [u8]) {
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        // Desktop RGB is opaque; GDI and some duplication drivers leave alpha undefined/zero.
        pixel[3] = 255;
    }
}

pub(crate) fn capture(region: (i32, i32, i32, i32)) -> Result<(u32, u32, Vec<u8>), String> {
    let width = region.2.checked_sub(region.0).filter(|n| *n > 0).ok_or("截图宽度无效")?;
    let height = region.3.checked_sub(region.1).filter(|n| *n > 0).ok_or("截图高度无效")?;
    let length = (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4))
        .filter(|n| *n <= 256 * 1024 * 1024).ok_or("截图尺寸过大")?;
    // SAFETY: obtaining the current desktop DC, owned and released by ScreenDc.
    let screen = ScreenDc(unsafe { GetDC(None) });
    if screen.0.is_invalid() { return Err("无法读取当前桌面".into()); }
    // SAFETY: source DC is live; the new DC is thread-local and owned by MemoryDc.
    let memory = MemoryDc(unsafe { CreateCompatibleDC(Some(screen.0)) });
    if memory.0.is_invalid() { return Err("无法创建截图缓冲区".into()); }
    let info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: width, biHeight: -height,
        biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default()
    }, ..Default::default() };
    let mut bits = std::ptr::null_mut();
    // SAFETY: validated top-down 32-bit dimensions and a live out pointer; Bitmap owns the allocation.
    let bitmap = Bitmap(unsafe { CreateDIBSection(Some(screen.0), &info, DIB_RGB_COLORS, &mut bits, None, 0) }
        .map_err(|error| error.to_string())?);
    if bits.is_null() { return Err("截图像素缓冲区为空".into()); }
    // SAFETY: select a live bitmap into this thread's compatible DC; Selection restores the original.
    let old = unsafe { SelectObject(memory.0, bitmap.0.into()) };
    if old.is_invalid() { return Err("无法准备截图缓冲区".into()); }
    let _selection = Selection(&memory, old);
    // SAFETY: target allocation exactly matches the requested rectangle. Coordinates may be negative
    // for monitors left/above the primary monitor. Overlay has been hidden and DWM flushed by caller.
    unsafe { BitBlt(memory.0, 0, 0, width, height, Some(screen.0), region.0, region.1, SRCCOPY | CAPTUREBLT) }
        .map_err(|error| error.to_string())?;
    // SAFETY: finish this thread's GDI batch before reading the DIB's memory.
    if !unsafe { GdiFlush() }.as_bool() { return Err("截图缓冲区尚未完成".into()); }
    // SAFETY: DIB allocation holds exactly `length` initialized bytes and remains owned by bitmap.
    let mut rgba = unsafe { std::slice::from_raw_parts(bits.cast::<u8>(), length) }.to_vec();
    opaque_rgba(&mut rgba);
    Ok((width as u32, height as u32, rgba))
}

#[cfg(test)]
mod tests {
    #[test]
    fn desktop_pixels_with_undefined_alpha_remain_visible() {
        let mut pixels = [9, 24, 240, 0, 51, 100, 77, 17];
        super::opaque_rgba(&mut pixels);
        assert_eq!(pixels, [240, 24, 9, 255, 77, 100, 51, 255]);
    }
    #[test]
    fn invalid_dimensions_are_rejected_before_allocating() {
        assert!(super::capture((0, 0, 0, 1)).is_err());
        assert!(super::capture((0, 0, 32768, 32768)).is_err());
    }
}
