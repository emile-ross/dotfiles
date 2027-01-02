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


fn match_package(name : &'static str) -> ConfigType{
    match name {
        "bash" => todo!("not implemented"),
        "bpyt" => todo!("not implemented"),
        "bpytop" => todo!("not implemented"),
        "btop" => todo!("not implemented"),
        "cava" => todo!("not implemented"),
        "fast" => todo!("not implemented"),
        "fastfetch" => todo!("not implemented"),
        "fuzz" => todo!("not implemented"), 
        "fuzzel" => todo!("not implemented"),
        "gtkl" => todo!("not implemented"),
        "gtklock" => todo!("not implemented"),
        "hyprland" | "Hyprland" | "hypr" | "Hypr" => todo!("not implemented"),
        "kitty" => todo!("not implemented"),
        "mpv" => todo!("not implemented"),
        "nvim" | "neovim" | "Neovim" | "NeoVim" | "Nvim" => todo!("not implemented"),
        "sway" => todo!("not implemented"),
        "swaywm" => todo!(" => not implemented"),
        "wayb" => todo!("not implemented"),
        "waybar" => todo!("not implemented"),
        "zsh" => todo!("not implemented"),
        &_ => println!("Unknown")
    }
}
