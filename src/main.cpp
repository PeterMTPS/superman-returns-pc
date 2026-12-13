// Superman Returns (Xbox 360, title 454107ED) - native PC port.

#include <filesystem>

#include <rex/app/title_app.h>
#include <rex/hid/input_system.h>
#include <rex/kernel/title_paths.h>
#include <rex/ui/ui_system.h>

#include <windows.h>

#include "generated/default/superman_returns_init.h"

namespace {

// The folder with default.xex: game/ next to the executable, or in a parent folder when the
// program runs from the build tree.
std::filesystem::path FindGameRoot() {
  wchar_t exe[32768];
  const DWORD length = GetModuleFileNameW(nullptr, exe, static_cast<DWORD>(std::size(exe)));
  std::filesystem::path folder = std::filesystem::path(exe, exe + length).parent_path();
  for (int depth = 0; depth < 6 && !folder.empty(); ++depth) {
    std::error_code ec;
    if (std::filesystem::exists(folder / "game" / "default.xex", ec)) {
      return folder / "game";
    }
    if (folder == folder.parent_path()) break;
    folder = folder.parent_path();
  }
  return {};
}

}  // namespace

class SupermanReturnsApp : public rex::app::TitleApp {
 public:
  SupermanReturnsApp() : TitleApp("superman_returns", kPPCImageConfig) {}

 protected:
  // Title layer defaults. The config file, the environment and the command line override them.
  rex::Result<void> OnConfigure(rex::SettingsRegistry& settings) override {
    REX_TRY_VOID(TitleApp::OnConfigure(settings));
    if (const auto root = FindGameRoot(); !root.empty()) {
      REX_TRY_VOID(GetTitleRuntime().GetTitlePaths().game_root.Set(root));
    }
    REX_TRY_VOID(GetUI().GetSettings().title.Set("Superman Returns"));
    auto& input = GetInput().GetSettings();
    REX_TRY_VOID(input.mnk_mode.Set(true));
    REX_TRY_VOID(input.mnk_mouse.Set(true));
    return rex::Ok();
  }
};

REX_TITLE_APP(SupermanReturnsApp)
