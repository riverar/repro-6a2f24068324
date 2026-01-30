use windows::Win32::Media::Audio::{CALLBACK_NULL, HMIDIOUT, midiOutGetNumDevs, midiOutOpen};

fn main() -> windows::core::Result<()> {
    unsafe {
        dbg!(midiOutGetNumDevs());

        let mut handle = HMIDIOUT::default();
        let result = midiOutOpen(&mut handle, 0, None, None, CALLBACK_NULL);
        if result != 0 {
            println!("Failed to open MIDI output device. {result}");
        } else {
            println!("Successfully opened MIDI output device.");
        }
    }

    Ok(())
}
