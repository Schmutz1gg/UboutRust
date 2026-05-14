use std::collections::HashMap;

pub struct ShipInput {
    pub v_t_kmh: f64,
    pub v_f_kmh: f64,
    pub d_km: f64,
    pub bearing: f64,
    pub b_deg: f64,
}

#[derive(Debug, Clone)]
pub struct ShipCalc {
    pub v_t_kmh: f64,
    pub v_f_kmh: f64,
    pub d_km: f64,
    pub bearing: f64,
    pub b_deg: f64,
    pub t_sec: f64,
    pub s_km: f64,
    pub launch_bearing: f64,
}

#[derive(Debug, Clone)]
pub struct ShipFinal {
    pub v_t_kmh: f64,
    pub v_f_kmh: f64,
    pub d_km: f64,
    pub bearing: f64,
    pub b_deg: f64,
    pub t_sec: f64,
    pub s_km: f64,
    pub launch_bearing: f64,
    pub delay: f64,
    pub launch_order: u32,
}

#[derive(Debug, Clone)]
pub struct ShipError {
    pub v_t_kmh: f64,
    pub v_f_kmh: f64,
    pub d_km: f64,
    pub bearing: f64,
    pub b_deg: f64,
    pub message: String,
}


#[derive(Debug, Clone)]
pub enum ShipResult {
    Success(ShipFinal),
    Error(ShipError),
}

pub fn calculate_time_and_path(ships: &HashMap<String, ShipInput>) -> HashMap<String, Result<ShipCalc, ShipError>> {
    let mut results = HashMap::new();

    for (id, ship) in ships {
        let v_t = ship.v_t_kmh / 3600.0;
        let v_f = ship.v_f_kmh / 3600.0;
        let b_rad = ship.b_deg.to_radians();

        let v_diff_sq = v_t.powi(2) - (v_f * b_rad.sin()).powi(2);
        if v_diff_sq < 0.0 {
            results.insert(id.clone(), Err(ShipError {
                v_t_kmh: ship.v_t_kmh,
                v_f_kmh: ship.v_f_kmh,
                d_km: ship.d_km,
                bearing: ship.bearing,
                b_deg: ship.b_deg,
                message: "Цель не может быть перехвачена".to_string(),
            }));
            continue;
        }

        let numerator = v_diff_sq.sqrt() - v_f * b_rad.cos();
        let denominator = v_t.powi(2) - v_f.powi(2);
        if denominator == 0.0 {
            results.insert(id.clone(), Err(ShipError {
                v_t_kmh: ship.v_t_kmh,
                v_f_kmh: ship.v_f_kmh,
                d_km: ship.d_km,
                bearing: ship.bearing,
                b_deg: ship.b_deg,
                message: "Делитель равен нулю".to_string(),
            }));
            continue;
        }

        let t_sec = ship.d_km * numerator / denominator;
        let s_km = v_t * t_sec;

        let sin_alpha = (v_f * b_rad.sin()) / v_t;
        if sin_alpha < -1.0 || sin_alpha > 1.0 {
            results.insert(id.clone(), Err(ShipError {
                v_t_kmh: ship.v_t_kmh,
                v_f_kmh: ship.v_f_kmh,
                d_km: ship.d_km,
                bearing: ship.bearing,
                b_deg: ship.b_deg,
                message: "Ошибка asin".to_string(),
            }));
            continue;
        }
        let alpha_rad = sin_alpha.asin();
        let alpha_deg = alpha_rad.to_degrees();
        let launch_bearing = (ship.bearing + alpha_deg).rem_euclid(360.0);

        results.insert(id.clone(), Ok(ShipCalc {
            v_t_kmh: ship.v_t_kmh,
            v_f_kmh: ship.v_f_kmh,
            d_km: ship.d_km,
            bearing: ship.bearing,
            b_deg: ship.b_deg,
            t_sec,
            s_km,
            launch_bearing,
        }));
    }
    results
}

pub fn add_delay_and_order(
    calc_results: HashMap<String, Result<ShipCalc, ShipError>>,
) -> HashMap<String, ShipResult> {
    let success_map: HashMap<_, _> = calc_results
        .iter()
        .filter_map(|(id, r)| r.as_ref().ok().map(|calc| (id.clone(), calc.clone())))
        .collect();

    let max_t = success_map
        .values()
        .map(|c| c.t_sec)
        .fold(f64::NEG_INFINITY, f64::max);

    let mut final_results = HashMap::new();

    for (id, calc_res) in calc_results {
        match calc_res {
            Ok(calc) => {
                let delay = (max_t - calc.t_sec).max(0.0);
                let delay_rounded = (delay * 10.0).round() / 10.0;
                final_results.insert(id, ShipResult::Success(ShipFinal {
                    v_t_kmh: calc.v_t_kmh,
                    v_f_kmh: calc.v_f_kmh,
                    d_km: calc.d_km,
                    bearing: calc.bearing,
                    b_deg: calc.b_deg,
                    t_sec: calc.t_sec,
                    s_km: calc.s_km,
                    launch_bearing: calc.launch_bearing,
                    delay: delay_rounded,
                    launch_order: 0,
                }));
            }
            Err(err) => {
                final_results.insert(id, ShipResult::Error(err));
            }
        }
    }

    let mut success_vec: Vec<_> = final_results
        .iter_mut()
        .filter_map(|(id, r)| {
            if let ShipResult::Success(s) = r {
                Some((id.clone(), s))
            } else {
                None
            }
        })
        .collect();

    success_vec.sort_by(|a, b| {
        a.1.delay
            .partial_cmp(&b.1.delay)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for (i, (_, ship)) in success_vec.iter_mut().enumerate() {
        ship.launch_order = (i + 1) as u32;
    }

    final_results
}
