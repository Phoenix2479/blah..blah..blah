use bbb_audio::AudioChunk;
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn generate_sine_wave(sample_rate: u32, duration_sec: f32, freq: f32) -> Vec<f32> {
    let num_samples = (sample_rate as f32 * duration_sec) as usize;
    (0..num_samples)
        .map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / sample_rate as f32).sin())
        .collect()
}

fn bench_resample(c: &mut Criterion) {
    let samples = generate_sine_wave(44100, 1.0, 440.0);
    let chunk = AudioChunk::new(samples, 44100, 1);

    c.bench_function("resample 44100->16000 (1s mono)", |b| {
        b.iter(|| black_box(chunk.resample(16000).unwrap()))
    });
}

fn bench_to_mono(c: &mut Criterion) {
    // Create a 1-second stereo signal at 44100 Hz
    let left = generate_sine_wave(44100, 1.0, 440.0);
    let right = generate_sine_wave(44100, 1.0, 880.0);
    let mut interleaved = Vec::with_capacity(left.len() * 2);
    for i in 0..left.len() {
        interleaved.push(left[i]);
        interleaved.push(right[i]);
    }
    let chunk = AudioChunk::new(interleaved, 44100, 2);

    c.bench_function("to_mono stereo->mono (1s 44.1kHz)", |b| {
        b.iter(|| black_box(chunk.to_mono()))
    });
}

fn bench_rms(c: &mut Criterion) {
    let samples = generate_sine_wave(16000, 1.0, 440.0);
    let chunk = AudioChunk::new(samples, 16000, 1);

    c.bench_function("rms (1s 16kHz)", |b| b.iter(|| black_box(chunk.rms())));
}

fn bench_silence_detection(c: &mut Criterion) {
    let samples = vec![0.001f32; 16000]; // 1s of near-silence
    let chunk = AudioChunk::new(samples, 16000, 1);

    c.bench_function("is_silent (1s 16kHz)", |b| {
        b.iter(|| black_box(chunk.is_silent(0.01)))
    });
}

criterion_group!(
    benches,
    bench_resample,
    bench_to_mono,
    bench_rms,
    bench_silence_detection
);
criterion_main!(benches);
