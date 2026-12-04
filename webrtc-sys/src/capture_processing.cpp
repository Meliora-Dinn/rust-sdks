/*
 * Ajout de Haven : voir include/livekit/capture_processing.h.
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

#include "livekit/capture_processing.h"

#include <algorithm>
#include <atomic>
#include <string>

#include "modules/audio_processing/audio_buffer.h"
#include "rust/cxx.h"
#include "webrtc-sys/src/capture_processing.rs.h"

namespace livekit_ffi {

namespace {

std::atomic<bool> g_classic_noise_suppression{true};

// Le son arrive en pleine bande, à la fréquence de traitement de l'APM, en
// flottants à l'échelle des entiers sur 16 bits, par trames de 10 ms. Le
// premier canal est traité, puis recopié dans les autres : le son d'un micro
// est traité en mono.
class HavenCaptureProcessing : public webrtc::CustomProcessing {
 public:
  void Initialize(int sample_rate_hz, int /* num_channels */) override {
    sample_rate_hz_ = sample_rate_hz;
  }

  void Process(webrtc::AudioBuffer* audio) override {
    const size_t frames = audio->num_frames();
    const size_t channels = audio->num_channels();
    if (frames == 0 || channels == 0) {
      return;
    }
    float* const* data = audio->channels();
    haven_process_capture(rust::Slice<float>(data[0], frames),
                          sample_rate_hz_);
    for (size_t channel = 1; channel < channels; ++channel) {
      std::copy(data[0], data[0] + frames, data[channel]);
    }
  }

  std::string ToString() const override { return "HavenCaptureProcessing"; }

  void SetRuntimeSetting(
      webrtc::AudioProcessing::RuntimeSetting /* setting */) override {}

 private:
  int sample_rate_hz_ = 0;
};

}  // namespace

std::unique_ptr<webrtc::CustomProcessing> create_capture_post_processing() {
  return std::make_unique<HavenCaptureProcessing>();
}

void set_classic_noise_suppression(bool enabled) {
  g_classic_noise_suppression.store(enabled);
}

bool classic_noise_suppression() {
  return g_classic_noise_suppression.load();
}

}  // namespace livekit_ffi
