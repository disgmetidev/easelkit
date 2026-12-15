/// Gaussian blur approximated the way the SVG specification describes: a true kernel for
/// small sigma, three box blurs otherwise. `data` holds `channels` interleaved bytes per pixel.
pub fn blur(data: &mut [u8], width: usize, height: usize, channels: usize, sigma: f64) {
    if sigma.is_nan() || sigma <= 0.0 || width == 0 || height == 0 || data.len() != width * height * channels {
        return;
    }
    let mut tmp = vec![0u8; data.len()];
    if sigma < 2.0 {
        let kernel = gaussian_kernel(sigma);
        kernel_pass(data, &mut tmp, width, height, channels, &kernel, true);
        kernel_pass(&tmp, data, width, height, channels, &kernel, false);
        return;
    }
    let d = (sigma * 3.0 * (2.0 * std::f64::consts::PI).sqrt() / 4.0 + 0.5).floor() as usize;
    let boxes: [(usize, usize); 3] = if d % 2 == 1 {
        [(d / 2, d / 2); 3]
    } else {
        [(d / 2, d / 2 - 1), (d / 2 - 1, d / 2), (d / 2, d / 2)]
    };
    for (left, right) in boxes {
        box_pass(data, &mut tmp, width, height, channels, left, right);
        box_pass_vertical(&tmp, data, width * channels, height, left, right);
    }
}

fn gaussian_kernel(sigma: f64) -> Vec<f32> {
    let radius = (sigma * 3.0).ceil() as i32;
    let mut k: Vec<f32> = (-radius..=radius)
        .map(|i| (-(i * i) as f64 / (2.0 * sigma * sigma)).exp() as f32)
        .collect();
    let sum: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= sum);
    k
}

fn kernel_pass(src: &[u8], dst: &mut [u8], w: usize, h: usize, ch: usize, kernel: &[f32], horizontal: bool) {
    let radius = (kernel.len() / 2) as isize;
    let (len, lines, step, line_step) = if horizontal { (w, h, ch, w * ch) } else { (h, w, w * ch, ch) };
    for line in 0..lines {
        for c in 0..ch {
            let base = line * line_step + c;
            for i in 0..len as isize {
                let mut acc = 0.0f32;
                for (k, weight) in kernel.iter().enumerate() {
                    let j = i + k as isize - radius;
                    if j >= 0 && j < len as isize {
                        acc += *weight * src[base + j as usize * step] as f32;
                    }
                }
                dst[base + i as usize * step] = (acc + 0.5) as u8;
            }
        }
    }
}

/// Division by the window size as a multiply and shift. Exact while 255 * size * size < 2^32.
fn divider(size: u32) -> impl Fn(u32) -> u8 {
    let exact = (255u64 * size as u64 * size as u64) < (1 << 32);
    let m = (1u64 << 32) / size as u64 + 1;
    let half = size / 2;
    move |sum| if exact { (((sum + half) as u64 * m) >> 32) as u8 } else { ((sum + half) / size) as u8 }
}

fn box_pass_vertical(src: &[u8], dst: &mut [u8], row_len: usize, h: usize, left: usize, right: usize) {
    let size = (left + right + 1) as u32;
    let div = divider(size);
    let row = |i: usize| &src[i * row_len..][..row_len];
    let mut sums = vec![0u32; row_len];
    for i in 0..=right.min(h - 1) {
        for (s, v) in sums.iter_mut().zip(row(i)) {
            *s += *v as u32;
        }
    }
    for i in 0..h {
        for (d, s) in dst[i * row_len..][..row_len].iter_mut().zip(&sums) {
            *d = div(*s);
        }
        let incoming = i + right + 1;
        if incoming < h {
            for (s, v) in sums.iter_mut().zip(row(incoming)) {
                *s += *v as u32;
            }
        }
        if i >= left {
            for (s, v) in sums.iter_mut().zip(row(i - left)) {
                *s -= *v as u32;
            }
        }
    }
}

fn box_pass(src: &[u8], dst: &mut [u8], w: usize, h: usize, ch: usize, left: usize, right: usize) {
    let size = (left + right + 1) as u32;
    let div = divider(size);
    for line in 0..h {
        let from = &src[line * w * ch..][..w * ch];
        let to = &mut dst[line * w * ch..][..w * ch];
        if from.iter().all(|v| *v == 0) {
            to.fill(0);
            continue;
        }
        for c in 0..ch {
            // Window covers [i - left, i + right]; pixels outside the image count as zero.
            let mut sum: u32 = (0..=right.min(w - 1)).map(|i| from[i * ch + c] as u32).sum();
            for i in 0..w {
                to[i * ch + c] = div(sum);
                let incoming = i + right + 1;
                if incoming < w {
                    sum += from[incoming * ch + c] as u32;
                }
                if i >= left {
                    sum -= from[(i - left) * ch + c] as u32;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(w: usize, h: usize) -> Vec<u8> {
        let mut d = vec![0u8; w * h];
        d[(h / 2) * w + w / 2] = 255;
        d
    }

    #[test]
    fn blur_spreads_and_roughly_preserves_mass() {
        for sigma in [1.0, 3.0, 6.0] {
            let (w, h) = (41, 41);
            let mut d: Vec<u8> = vec![255; w * h];
            d.iter_mut().for_each(|v| *v = 0);
            for y in 15..26 {
                for x in 15..26 {
                    d[y * w + x] = 255;
                }
            }
            let before: u32 = d.iter().map(|v| *v as u32).sum();
            blur(&mut d, w, h, 1, sigma);
            let after: u32 = d.iter().map(|v| *v as u32).sum();
            assert!((after as f64 - before as f64).abs() / (before as f64) < 0.03, "sigma {sigma}: {before} -> {after}");
            assert!(d[0] == 0 || sigma > 5.0);
            assert!(d[20 * w + 12] > 0 && d[20 * w + 12] < 255, "edge softens for sigma {sigma}");
        }
    }

    #[test]
    fn blur_is_symmetric() {
        let (w, h) = (31, 31);
        let mut d = dot(w, h);
        blur(&mut d, w, h, 1, 3.0);
        assert_eq!(d[15 * w + 10], d[15 * w + 20]);
        assert_eq!(d[10 * w + 15], d[20 * w + 15]);
        assert!(d[15 * w + 15] > d[15 * w + 18]);
    }

    #[test]
    fn zero_or_invalid_sigma_does_nothing() {
        let mut d = dot(9, 9);
        let copy = d.clone();
        blur(&mut d, 9, 9, 1, 0.0);
        blur(&mut d, 9, 9, 1, f64::NAN);
        assert_eq!(d, copy);
    }

    #[test]
    fn channels_are_blurred_independently() {
        let (w, h) = (15, 15);
        let mut d = vec![0u8; w * h * 2];
        d[(7 * w + 7) * 2] = 255;
        blur(&mut d, w, h, 2, 2.0);
        assert!(d.iter().skip(1).step_by(2).all(|v| *v == 0));
        assert!(d.iter().step_by(2).filter(|v| **v > 0).count() > 9);
    }
}
