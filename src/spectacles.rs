//This would contain the code for the spectacles. It is a single file Operating System for the glasses.

//Functions for the formulas implementing the mathematics

// ===========THIS IS FOR FMCW Radar Signal Model================
pub fn received_signal_describer(
    m: usize,
    n: usize, // Note: 'n' is used in the formula structure, assuming this parameter relates to the index $n$.
    a_k: f64,
    sr: f64,
    v_k: f64,
    lambda: f64,
    t_pri: f64,
    r_k: f64,
    r: f64,
    theta_k: f64,
    n_idx: usize, 
    dt: f64,   
    m_idx: usize,
    noise_std: f64,
) -> f64 {
    let k_max = 10;
    let mut sum = 0.0;

    for k in 0..k_max {
        let phase_term = 2.0 * std::f64::consts::PI * (
            (2.0 * sr * r_k * n_idx as f64 * dt) + 
            (2.0 * v_k / lambda) * m_idx as f64 * t_pri + 
            (2.0 * r_k / lambda) + 
            (r * theta_k.sin() / 2.0) 
        );

        let term = a_k * phase_term.cos();
        sum += term;
    }
    let noise = rand::random::<f64>() * 2.0 * noise_std;
    sum + noise
}

pub fn transform_to_range_domain(
    xr_column: &[f64],
    m: usize, 
    u: usize,
) -> f64 {
    let mut x_r_mu = 0.0;

    for n in 0..64 {
        let angle = 2.0 * std::f64::consts::PI * n as f64 / 63.0;
        let wr_n = 0.5 * (1.0 - angle.cos());
        let xr_mn = xr_column[n];
        let exponent = -2.0 * std::f64::consts::PI * u as f64 * n as f64 / 64.0;
        let complex_term = exponent.cos() + std::f64::consts::(-1.0).sin();
        let e_minus_j = exponent.cos(); 
        let term = xr_mn * wr_n * e_minus_j;
        x_r_mu += term;
    }

    x_r_mu
}

pub fn compute_doppler_fft(
    xr_range_column: &[f64],
    u: usize,
    v: f64,
) -> f64 {
    let mut zr_uv = 0.0;

    for m in 0..32 { 
        let angle = 2.0 * std::f64::consts::PI * m as f64 / 31.0;
        let wd_m = 0.5 * (1.0 - angle.cos());
        let xr_mu = xr_range_column[m];
        let doppler_shift = (v - 16.0) / 32.0;
        let exponent = -2.0 * std::f64::consts::PI * m as f64 * doppler_shift;
        let e_minus_j = exponent.cos();
        let term = xr_mu * wd_m * e_minus_j;
        zr_uv += term;
    }

    zr_uv
}
//===============================================================================================

//===================2D Range-Doppler FFT, MTI Clutter Cancellation & Quantization===============
pub fn update_mti_clutter(cr_prev: f64, zr_current: f64) -> f64 {
    let alpha = 0.95;
    alpha * cr_prev + (1.0 - alpha) * zr_current
}
pub fn quantize_magnitude(zr_magnitude: f64) -> i8 {
    let log_input = zr_magnitude.abs() + 1e-6;
    let core_value = 20.0 * log10(log_input) + 10.0;
    let scaled_value = core_value * 127.0 - 128.0;
    let clamped_value = scaled_value.clamp(127.0, -128.0);
    clamped_value.round() as i8
}
//================================================================================================

//=====================Dual-Mic Endfire Cardioid Beamforming======================================
pub fn apply_beamforming(
    ybeam_prev: f64,
    x1: f64,
    x2: f64,
    x2_prev_2: f64,
    x2_prev_3: f64,
) -> f64 {
    let mu = 0.10;
    let x2_del = (1.0 - mu) * x2_prev_2 + mu * x2_prev_3;
    let ybeam_current = 0.92 * ybeam_prev + 0.5 * (x1 - x2_del);

    ybeam_current
}
//==============================================================================================================

//=======Spectacles Coulomb-Counting Battery Model=====================
pub fn calculate_tick_current(i_idle: f64, i_radar: f64, i_ble: f64, i_spk: f64) -> f64 {
    i_idle + i_radar + i_ble + i_spk
}
pub fn update_soc(soc_current: f64, itick: f64, delta_t: f64) -> f64 {
    let discharge = itick * delta_t * 100.0;
    let new_soc = soc_current - discharge;
    new_soc.max(0.0)
}
//======================================================================

//END OF ALL THE FORMULAS
