use std::env;

enum ConfigType {
    Alacritty,
    Bash,
    Bpytop,
    Btop,
    Cava,
    Fastfetch,
    Fuzzel,
    Gtklock,
    Hyprland,
    Kitty,
    Mpv,
    Nvim,
    Rofi,
    Sway,
    SwayBg,
    SwayNc,
    Waybar,
    Wlogout
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let argument = args.get(1).
        expect("expected at least one program to backup");
    println!("{argument}");
}


impl ConfigType {
    fn match_package(name : &'static str) -> Option<ConfigType>{
        match name {
            "bash" => Some(ConfigType::Bash),
            "bpyt" | "bpytop" => Some(ConfigType::Bpytop),
            "btop" => Some(ConfigType::Btop),
            "cava" => Some(ConfigType::Cava),
            "fast" | "fastfetch" => Some(ConfigType::Fastfetch),
            "fuzz" | "fuzzel" => Some(ConfigType::Fuzzel),
            "gtkl" | "gtklock" => Some(ConfigType::Gtklock),
            "hyprland" | "Hyprland" | "hypr" | "Hypr" => Some(ConfigType::Hyprland),
            "kitty" => Some(ConfigType::Kitty),
            "mpv" => Some(ConfigType::Mpv),
            "nvim" | "neovim" | "Neovim" | "NeoVim" | "Nvim" => Some(ConfigType::Nvim),
            "sway" | "swaywm" => Some(ConfigType::Sway),
            "swaybg" | "sway-bg" => Some(ConfigType::SwayBg),
            "swaync" | "sway-nc" => Some(ConfigType::SwayNc),
            "wayb" | "waybar" => Some(ConfigType::Waybar),
            "zsh" => todo!("not implemented"),
            &_ => None
        }
    }
    
    fn enum_to_vec(&self) {
        match self {

        }
    }
}
