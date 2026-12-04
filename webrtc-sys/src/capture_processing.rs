// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Ajout de Haven : un traitement du son du micro, écrit en Rust, posé dans le
//! module de traitement du son (APM) de WebRTC, après l'annulation d'écho.

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Mutex, PoisonError};

#[cxx::bridge(namespace = "livekit_ffi")]
pub mod ffi {
    unsafe extern "C++" {
        include!("livekit/capture_processing.h");

        fn set_classic_noise_suppression(enabled: bool);
        fn classic_noise_suppression() -> bool;
    }

    extern "Rust" {
        fn haven_process_capture(data: &mut [f32], sample_rate: i32);
    }
}

/// Le traitement du micro : une trame de 10 ms, en pleine bande, à la fréquence
/// donnée, en flottants à l'échelle des entiers sur 16 bits, modifiée sur place.
pub type CaptureProcessor = Box<dyn FnMut(&mut [f32], i32) + Send>;

static PROCESSOR: Mutex<Option<CaptureProcessor>> = Mutex::new(None);

/// Installe (ou retire, avec `None`) le traitement du micro.
pub fn set_capture_processor(processor: Option<CaptureProcessor>) {
    *PROCESSOR.lock().unwrap_or_else(PoisonError::into_inner) = processor;
}

fn haven_process_capture(data: &mut [f32], sample_rate: i32) {
    let mut processor = PROCESSOR.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(process) = processor.as_mut() {
        // Une panique ne doit pas traverser le C++ : le traitement fautif est retiré.
        if catch_unwind(AssertUnwindSafe(|| process(data, sample_rate))).is_err() {
            log::error!("capture processor panicked, removed");
            *processor = None;
        }
    }
}
