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
    Btop,
    Cava,
    Fastfetch,
    Fuzzel,
    Rofi,
    Sway,
    SwayBg,
    SwayNc,
    Waybar,
    Wlogout
}


fn match_package(name : &'static str) -> Option<ConfigType>{
    match name {
        "bash" => todo!("not implemented"),
        "bpyt" | "bpytop" => todo!("not implemented"),
        "btop" => todo!("not implemented"),
        "cava" => todo!("not implemented"),
        "fast" | "fastfetch" => todo!("not implemented"),
        "fuzz" | "fuzzel" => todo!("not implemented"),
        "gtkl" | "gtklock" => todo!("not implemented"),
        "hyprland" | "Hyprland" | "hypr" | "Hypr" => todo!("not implemented"),
        "kitty" => todo!("not implemented"),
        "mpv" => todo!("not implemented"),
        "nvim" | "neovim" | "Neovim" | "NeoVim" | "Nvim" => todo!("not implemented"),
        "sway" | "swaywm" => todo!(" => not implemented"),
        "wayb" | "waybar" => todo!("not implemented"),
        "zsh" => todo!("not implemented"),
        &_ => None
    }
}
