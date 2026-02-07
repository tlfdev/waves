use std::env;
use std::f32::consts::PI;
use std::path::Path;

#[inline(always)]
fn usage(name: &str) -> ! {
    eprintln!("Usage: {name} <frequency_hz> <duration_ms> [output.wav]");
    eprintln!("Generates a sine wave tone at the specified frequency and duration, and saves it as a WAV file.");
    eprintln!("Example: {name} 440 1500 out.wav");
    eprintln!("This generates a 440 Hz tone that lasts for 1500 ms and saves it as out.wav");
    eprintln!("If output.wav is not provided, the file will be named <frequency_hz>hz_<duration_ms>ms.wav");
    std::process::exit(2);
}

/*
*Parse a float command line argument.
* If parsing fails, print an error and exit.
* `name` is used in the error message to indicate which argument is invalid.
*/
#[inline]
fn parse_f32(progname:&str, s: &str, name: &str) -> f32 {
    s.parse::<f32>().unwrap_or_else(|e| {
        eprintln!("Invalid {name}: {s} ({e})");
        usage(progname);
    })
}

/*
*Parse an unsigned integer command line argument.
* If parsing fails, print an error and exit.
* `name` is used in the error message to indicate which argument is invalid.
*/
#[inline]
fn parse_u32(progname:&str, s: &str, name: &str) -> u32 {
    s.parse::<u32>().unwrap_or_else(|e| {
        eprintln!("Invalid {name}: {s} ({e})");
        usage(progname);
    })
}

/*
* Clamp a floating-point value to the range of [-1.0, 1.0] and convert it to a 16-bit integer.
*We then normalize the final value by multiplying it by i16::MAX.
*/
#[inline(always)]
fn clamp_i16(x: f32) -> i16 {
    let y = x.max(-1.0).min(1.0);
    (y * i16::MAX as f32) as i16
}

fn write_sine_wav<P: AsRef<Path>>(
    out_path: P,
    frequency_hz: f32,
    duration_ms: u32,
    sample_rate: u32,
    amplitude: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };  

    let mut writer = hound::WavWriter::create(out_path, spec)?;

    let duration_s = duration_ms as f32 / 1000.0;
    let total_samples = (duration_s * sample_rate as f32).round() as u32;

    // Phase in [0, 1)
    let mut phase: f32 = 0.0;
    let phase_step: f32 = frequency_hz / sample_rate as f32;

    for _ in 0..total_samples {
        // Generate a sine wave sample in [-1.0, 1.0], then scale by amplitude.
        // The sine function expects an angle in radians, so we multiply the phase by 2*PI.
        //Phase can be thought of as the position within one cycle of the sine wave, where 0.0 is the start of the cycle and 1.0 is the end (which wraps back to 0.0). By multiplying the phase by 2*PI, we convert this normalized phase into an angle in radians that can be used with the sine function to generate the correct waveform.
        //Amplitude is a scaling factor that controls the loudness of the generated tone. By multiplying the sine wave value (which is in the range [-1.0, 1.0]) by the amplitude, we can adjust how loud the output sound will be. An amplitude of 1.0 would produce a full-scale signal, while an amplitude of 0.2 (as used in this code) produces a quieter tone with headroom to prevent clipping.
        let sample = (2.0 * PI * phase).sin() * amplitude;
        //clamp the sample to the range of i16 and write it to the WAV file
        writer.write_sample(clamp_i16(sample))?;

        // Increment the phase for the next sample. If it exceeds 1.0, wrap it back around.
        //phase step is calculated by dividing the desired frequency (in Hz) by the sample rate (in samples per second).
        //Note that it's important to subtract 1.0 from the phase to prevent jitter and make sure that we don't overshoot.
        //For example, if phase is at 0.95 and we add a phase step of 0.1, we would get 1.05, which is greater than 1.0. By subtracting 1.0, we wrap it back to 0.05, which correctly represents the next position in the sine wave cycle without any discontinuity.
        phase += phase_step;
        if phase >= 1.0 {
            phase -= 1.0;
        }
    }

    writer.finalize()?;
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        usage(&args[0]);
    }

    let freq_hz = parse_f32(&args[0], &args[1], "frequency_hz");
    let duration_ms = parse_u32(&args[0], &args[2], "duration_ms");

    if freq_hz <= 0.0 {
        eprintln!("frequency_hz must be > 0");
        usage(&args[0]);
    }
if duration_ms < 100  {
        eprintln!("duration_ms must be >= 100");
        usage(&args[0]);
    }

    let out_name = if args.len() >= 4 {
        args[3].clone()
    } else {
        format!("{}hz_{}ms.wav", freq_hz, duration_ms)
    };

    let sample_rate:u32  = 44100;
    let amplitude:f32 = 0.5; //1.0 is full volume with no headroom

    if let Err(e) = write_sine_wav(out_name, freq_hz, duration_ms, sample_rate, amplitude) {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
