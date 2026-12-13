// Superman Returns (Xbox 360, title 454107ED) - native PC port.
//
// The SDK is C++, so this file only connects it to the Rust layer in rust/.

#include <string_view>

#include <rex/app/title_app.h>
#include <rex/logging/log_category.h>
#include <rex/settings_registry.h>

#include "generated/default/superman_returns_init.h"
#include "port.h"

class SupermanReturnsApp : public rex::app::TitleApp {
 public:
  SupermanReturnsApp() : TitleApp("superman_returns", kPPCImageConfig) {}

 protected:
  // Title layer: the config file, the environment and the command line override these values.
  rex::Result<void> OnConfigure(rex::SettingsRegistry& settings) override {
    REX_TRY_VOID(TitleApp::OnConfigure(settings));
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

  // The driver is loaded and the game has not started, so no pipeline exists yet.
  rex::Result<void> OnInit() override {
    REX_TRY_VOID(TitleApp::OnInit());
    switch (sr_patch_graphics_driver()) {
      case 0:
        REXLOG_INFO("Direct3D 12 driver: depth only shader fixed");
        break;
      case 2:
        REXLOG_WARN("Direct3D 12 driver: the defective depth shader was not found, so this SDK "
                    "version may not need the fix");
        break;
      default:
        break;
    }
    return rex::Ok();
  }
};

REX_TITLE_APP(SupermanReturnsApp)
