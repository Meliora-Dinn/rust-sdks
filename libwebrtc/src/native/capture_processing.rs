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

//! Ajout de Haven : un traitement du son du micro (celui du module audio de la
//! plateforme), posé dans le module de traitement du son de WebRTC, après
//! l'annulation d'écho et le gain automatique.

use webrtc_sys::capture_processing as sys_cp;

pub use sys_cp::CaptureProcessor;

/// Installe (ou retire, avec `None`) le traitement du micro. Il reçoit chaque
/// trame de 10 ms, en pleine bande, avec sa fréquence, en flottants à l'échelle
/// des entiers sur 16 bits, et la modifie sur place. Il tourne sur le fil de la
/// capture : il ne doit pas attendre.
pub fn set_capture_processor(processor: Option<CaptureProcessor>) {
    sys_cp::set_capture_processor(processor);
}

/// Coupe ou rallume la suppression du bruit classique de WebRTC. Elle vaut pour
/// les prochaines pistes du micro : la piste en cours garde son réglage.
pub fn set_classic_noise_suppression(enabled: bool) {
    sys_cp::ffi::set_classic_noise_suppression(enabled);
}

/// Si la suppression du bruit classique de WebRTC est demandée.
pub fn classic_noise_suppression() -> bool {
    sys_cp::ffi::classic_noise_suppression()
}
