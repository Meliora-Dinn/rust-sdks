/*
 * Ajout de Haven : un traitement du son du micro, écrit en Rust, posé dans le
 * module de traitement du son (APM) de WebRTC, après l'annulation d'écho.
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 *     http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

#pragma once

#include <memory>

#include "api/audio/audio_processing.h"

namespace livekit_ffi {

// Ajout de Haven : le sous-module de post-traitement de la capture, qui
// appelle le traitement installé côté Rust (`set_capture_processor`). Sans
// traitement installé, il ne change rien.
std::unique_ptr<webrtc::CustomProcessing> create_capture_post_processing();

// Ajout de Haven : la suppression du bruit classique de WebRTC pour les
// prochaines pistes du micro (`create_device_audio_track`). Vraie par défaut.
void set_classic_noise_suppression(bool enabled);
bool classic_noise_suppression();

}  // namespace livekit_ffi
