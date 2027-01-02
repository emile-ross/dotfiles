use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let argument = args.get(1).
        expect("expected at least one program to backup");
    println!("{argument}");
}

enum ConfigType {
    Alacritty,
    Bpytop,
    Bash,
    Btop,
    Cava,
    Fastfetch,
    Fuzzel,
    Rofi,
    Sway,
    Nvim,
    Hyprland,
    Gtklock,
    SwayBg,
    SwayNc,
    Kitty,
    Mpv,
    Waybar,
    Wlogout
}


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
        "sway" | "swaywm" => Some(ConfigType::Waybar),
        "wayb" | "waybar" => Some(ConfigType::Waybar),
        "zsh" => todo!("not implemented"),
        &_ => None
    }
}
