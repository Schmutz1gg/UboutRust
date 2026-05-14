
mod calculator;
use calculator::*;
use std::collections::HashMap;

fn main() {
    let mut input = HashMap::new();
    input.insert("A".into(), ShipInput { v_t_kmh: 56.0, v_f_kmh: 16.0, d_km: 2.3, bearing: 320.0, b_deg: 42.9 });
    input.insert("B".into(), ShipInput { v_t_kmh: 56.0, v_f_kmh: 16.0, d_km: 3.8, bearing: 317.0, b_deg: 39.9 });
    input.insert("C".into(), ShipInput { v_t_kmh: 56.0, v_f_kmh: 16.0, d_km: 1.7, bearing: 271.0, b_deg: -6.3 });
    input.insert("D".into(), ShipInput { v_t_kmh: 56.0, v_f_kmh: 16.0, d_km: 3.3, bearing: 259.0, b_deg: -18.9 });

    let calc = calculate_time_and_path(&input);
    let final_data = add_delay_and_order(calc);
    for (id, result) in &final_data {
        match result {
            ShipResult::Success(s) => {
                println!("Корабль {}: Т={:.1} с, S={:.2} км, пеленг пуска={:.1}°, delay={:.1} с, порядок={}",
                    id, s.t_sec, s.s_km, s.launch_bearing, s.delay, s.launch_order);
                println!("  (курс цели={:.1}°, скорость торпеды={:.1} км/ч, скорость цели={:.1} км/ч, дистанция={:.2} км)",
                    s.bearing, s.v_t_kmh, s.v_f_kmh, s.d_km);
            }
            ShipResult::Error(e) => {
                println!("Корабль {}: ОШИБКА - {}", id, e.message);
                println!("  (исходные: V_t={}, V_f={}, D={}, bearing={}, B={})",
                    e.v_t_kmh, e.v_f_kmh, e.d_km, e.bearing, e.b_deg);
            }
        }
    }
}
