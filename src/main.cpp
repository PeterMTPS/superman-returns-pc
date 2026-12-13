// Superman Returns (Xbox 360, title 454107ED) - native PC port.
//
// The SDK is C++, so this file only connects it to the Rust layer in rust/.

#include <string_view>

#include <rex/app/title_app.h>
#include <rex/logging/log_category.h>
#include <rex/setting.h>
#include <rex/settings_registry.h>

#include "generated/default/superman_returns_init.h"
#include "port.h"

class PortSettings : public rex::SettingOwner {
 public:
  PortSettings() : SettingOwner("port") {}

  REX_SETTING(i32, fps, 30, "Frames per second of the game. The console runs it at 30.",
              rex::Allowed("30", "60"), rex::kRequiresRestart);
};

class SupermanReturnsApp : public rex::app::TitleApp {
 public:
  SupermanReturnsApp() : TitleApp("superman_returns", kPPCImageConfig) {}

 protected:
  // Title layer: the config file, the environment and the command line override these values.
  rex::Result<void> OnConfigure(rex::SettingsRegistry& settings) override {
    REX_TRY_VOID(TitleApp::OnConfigure(settings));
    REX_TRY_VOID(settings.Register(port_));
    sr_default_settings(
        [](void* user, const char* name, size_t name_len, const char* value, size_t value_len) {
          const std::string_view key(name, name_len);
          auto set = static_cast<rex::SettingsRegistry*>(user)->SetText(
              rex::SettingLayer::kTitle, key, std::string_view(value, value_len));
          if (!set) {
            REXLOG_ERROR("port setting {} refused: {}", key, set.error().GetDescription());
          }
        },
        &settings);
    return rex::Ok();
  }

  // Every source of settings is read by now, and the game has not started.
  rex::Result<void> OnInit() override {
    REX_TRY_VOID(TitleApp::OnInit());
    sr_set_frame_rate(static_cast<uint8_t>(port_.fps.Get()));
    return rex::Ok();
  }

 private:
  PortSettings port_;
};

REX_TITLE_APP(SupermanReturnsApp)
