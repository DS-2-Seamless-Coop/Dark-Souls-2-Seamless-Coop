use std::env;

struct CoopConfig {
    max_players: u8,
    password: String,
    enemy_hp_scale_pct: u16,
    save_extension: String,
    allow_invaders: bool,
}

impl CoopConfig {
    fn render_ini(&self) -> String {
        format!(
            "[GAMEPLAY]\nallow_invaders = {}\n[SCALING]\nenemy_health_scaling = {}\n[PASSWORD]\ncooppassword = {}\n[SAVE]\nsave_file_extension = {}\n[SESSION]\nmax_players = {}\n",
            if self.allow_invaders { 1 } else { 0 },
            self.enemy_hp_scale_pct,
            self.password,
            self.save_extension,
            self.max_players
        )
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut cfg = CoopConfig {
        max_players: 6,
        password: "drangleic".into(),
        enemy_hp_scale_pct: 50,
        save_extension: "co2".into(),
        allow_invaders: false,
    };
    let mut i = 1;
    while i + 1 < args.len() {
        match args[i].as_str() {
            "--players" => cfg.max_players = args[i + 1].parse().unwrap_or(6).clamp(2, 6),
            "--password" => cfg.password = args[i + 1].clone(),
            "--hp-scale" => cfg.enemy_hp_scale_pct = args[i + 1].parse().unwrap_or(50),
            _ => {}
        }
        i += 2;
    }
    print!("{}", cfg.render_ini());
}
