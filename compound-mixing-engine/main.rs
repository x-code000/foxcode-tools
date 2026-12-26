use std::env;
use std::fs;
use std::io::{self, BufRead};
use std::process;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && args[1] == "--bench" {
        let n_str = if args.len() > 2 { &args[2] } else { &"100".to_string() };
        let n: usize = n_str.parse().unwrap_or(100);
        let start_time = Instant::now();
        let compounds = generate_synthetic(n);
        let top = find_top(compounds, 3);
        let elapsed_ms = start_time.elapsed().as_millis();
        println!("Bench: {} in {} ms", n, elapsed_ms);
        for item in top {
            println!(
                "{} | B:{} R:{} S:{}",
                item.0, item.1, item.2, item.3
            );
        }
        process::exit(0);
    }

    let mut compounds: Vec<Compound> = Vec::new();
    if args.len() > 1 {
        match fs::read_to_string(&args[1]) {
            Ok(content) => {
                let lines = content.lines();
                let mut first = true;
                for line in lines {
                    let line = line.trim();
                    if line.is_empty() {
                        continue;
                    }
                    let parts: Vec<&str> = line.split(',').collect();
                    if first {
                        first = false;
                        continue;
                    }
                    if parts.len() == 5 {
                        let name = parts[0].to_string();
                        let b1: f64 = parts[1].parse().unwrap_or(0.0);
                        let b2: f64 = parts[2].parse().unwrap_or(0.0);
                        let r1: f64 = parts[3].parse().unwrap_or(0.0);
                        let r2: f64 = parts[4].parse().unwrap_or(0.0);
                        let compound = Compound {
                            name: name,
                            benefits: vec![b1, b2],
                            risks: vec![r1, r2],
                        };
                        compounds.push(compound);
                    }
                }
            }
            Err(_) => {}
        }
    }

    if compounds.is_empty() {
        compounds = vec![
            Compound { name: "A".to_string(), benefits: vec![0.5, 0.2], risks: vec![0.1, 0.1] },
            Compound { name: "B".to_string(), benefits: vec![0.3, 0.4], risks: vec![0.2, 0.0] },
            Compound { name: "C".to_string(), benefits: vec![0.1, 0.5], risks: vec![0.0, 0.2] },
            Compound { name: "D".to_string(), benefits: vec![0.4, 0.1], risks: vec![0.1, 0.1] },
            Compound { name: "E".to_string(), benefits: vec![0.2, 0.3], risks: vec![0.0, 0.1] },
            Compound { name: "F".to_string(), benefits: vec![0.6, 0.0], risks: vec![0.2, 0.1] },
            Compound { name: "G".to_string(), benefits: vec![0.0, 0.6], risks: vec![0.1, 0.2] },
            Compound { name: "H".to_string(), benefits: vec![0.4, 0.4], risks: vec![0.1, 0.1] },
            Compound { name: "I".to_string(), benefits: vec![0.3, 0.3], risks: vec![0.0, 0.0] },
            Compound { name: "J".to_string(), benefits: vec![0.2, 0.2], risks: vec![0.1, 0.2] },
            Compound { name: "K".to_string(), benefits: vec![0.1, 0.1], risks: vec![0.0, 0.0] },
            Compound { name: "L".to_string(), benefits: vec![0.5, 0.5], risks: vec![0.5, 0.5] },
        ];
    }

    let top_pairs: Vec<(usize, f64)> = compounds
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let mut s_b: f64 = 0.0;
            for val in &c.benefits {
                s_b += *val;
            }
            let mut s_r: f64 = 0.0;
            for val in &c.risks {
                s_r += *val;
            }
            (i, s_b - s_r)
        })
        .collect();

    let mut sorted_indices: Vec<usize> = (0..compounds.len()).collect();
    sorted_indices.sort_by(|&a, &b| {
        top_pairs[b].1.partial_cmp(&top_pairs[a].1).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut pre_filtered: Vec<usize> = Vec::new();
    for idx in sorted_indices {
        if pre_filtered.len() >= 40 {
            break;
        }
        pre_filtered.push(idx);
    }

    // Manager fix: Qwen ratio generation summed to 0.7 and had type errors.
    let mut ratios: Vec<(f64, f64, f64)> = Vec::new();
    for i in 1..=8usize {
        for j in 1..=(9 - i) {
            let k = 10 - i - j;
            if k >= 1 {
                ratios.push((i as f64 / 10.0, j as f64 / 10.0, k as f64 / 10.0));
            }
        }
    }


    let mut h1_results: Vec<HypothResultDef> = Vec::new();
    let mut h2_results: Vec<HypothResultDef> = Vec::new();
    let mut h3_results: Vec<HypothResultDef> = Vec::new();
    let mut h4_results: Vec<HypothResultDef> = Vec::new();
    let mut h5_results: Vec<HypothResultDef> = Vec::new();

    for i_idx in 0..pre_filtered.len() {
        for j_idx in (i_idx + 1)..pre_filtered.len() {
            for k_idx in (j_idx + 1)..pre_filtered.len() {
                let idx_i: usize = pre_filtered[i_idx];
                let idx_j: usize = pre_filtered[j_idx];
                let idx_k: usize = pre_filtered[k_idx];
                let c_i = &compounds[idx_i];
                let c_j = &compounds[idx_j];
                let c_k = &compounds[idx_k];
                for (r_i, r_j, r_k) in &ratios {
                    let ri: f64 = *r_i;
                    let rj: f64 = *r_j;
                    let rk: f64 = *r_k;
                    let b_i = calc_weighted_benefit(c_i, ri);
                    let b_j = calc_weighted_benefit(c_j, rj);
                    let b_k = calc_weighted_benefit(c_k, rk);
                    let r_i_val = calc_weighted_risk(c_i, ri);
                    let r_j_val = calc_weighted_risk(c_j, rj);
                    let r_k_val = calc_weighted_risk(c_k, rk);
                    let mut b_tot: f64 = 0.0;
                    for x in &b_i {
                        b_tot += x;
                    }
                    for x in &b_j {
                        b_tot += x;
                    }
                    for x in &b_k {
                        b_tot += x;
                    }
                    let mut r_tot: f64 = 0.0;
                    r_tot += r_i_val;
                    r_tot += r_j_val;
                    r_tot += r_k_val;
                    let name_str: String = format!(
                        "{}:{:.1},{}:{:.1},{}:{:.1}",
                        c_i.name, ri, c_j.name, rj, c_k.name, rk
                    );

                    let s1: f64 = b_tot - r_tot;
                    h1_results.push(HypothResultDef { name: name_str.clone(), ratios: vec![ri, rj, rk], benefit: b_tot, risk: r_tot, score: s1 });

                    let s2: f64 = -r_tot + 0.5 * b_tot;
                    h2_results.push(HypothResultDef { name: name_str.clone(), ratios: vec![ri, rj, rk], benefit: b_tot, risk: r_tot, score: s2 });

                    let mut dist: f64 = 0.0;
                    let b1_dim: f64 = b_i[0] + b_j[0] + b_k[0];
                    let b2_dim: f64 = b_i[1] + b_j[1] + b_k[1];
                    dist = (b1_dim - 0.8).abs() + (b2_dim - 0.8).abs();
                    let s3: f64 = -dist;
                    h3_results.push(HypothResultDef { name: name_str.clone(), ratios: vec![ri, rj, rk], benefit: b_tot, risk: r_tot, score: s3 });

                    let mut syn: f64 = 0.0;
                    for b_idx in 0..2 {
                        let val_i: f64 = c_i.benefits[b_idx];
                        let val_j: f64 = c_j.benefits[b_idx];
                        let val_k: f64 = c_k.benefits[b_idx];
                        let min_val: f64 = val_i.min(val_j).min(val_k);
                        syn += min_val;
                    }
                    let s4: f64 = b_tot - r_tot + syn;
                    h4_results.push(HypothResultDef { name: name_str.clone(), ratios: vec![ri, rj, rk], benefit: b_tot, risk: r_tot, score: s4 });

                    let mut div: f64 = 0.0;
                    let mut b_vec: Vec<f64> = vec![b_i[0] + b_j[0] + b_k[0], b_i[1] + b_j[1] + b_k[1]];
                    for a_i in 0..b_vec.len() {
                        for b_i_idx in (a_i + 1)..b_vec.len() {
                            div += (b_vec[a_i] - b_vec[b_i_idx]).abs();
                        }
                    }
                    let s5: f64 = b_tot - r_tot + div;
                    h5_results.push(HypothResultDef { name: name_str.clone(), ratios: vec![ri, rj, rk], benefit: b_tot, risk: r_tot, score: s5 });
                }
            }
        }
    }

    sort_and_print_results(&mut h1_results, "H1");
    sort_and_print_results(&mut h2_results, "H2");
    sort_and_print_results(&mut h3_results, "H3");
    sort_and_print_results(&mut h4_results, "H4");
    sort_and_print_results(&mut h5_results, "H5");
}

fn generate_synthetic(n: usize) -> Vec<Compound> {
    if n == 0 {
        return Vec::new();
    }
    let mut compounds: Vec<Compound> = Vec::with_capacity(n);
    let mut state: u64 = 42;
    for i in 0..n {
        state = next_lcg(state);
        let b1: f64 = (state % 10000) as f64 / 10000.0;
        state = next_lcg(state);
        let b2: f64 = (state % 10000) as f64 / 10000.0;
        state = next_lcg(state);
        let r1: f64 = (state % 10000) as f64 / 10000.0;
        state = next_lcg(state);
        let r2: f64 = (state % 10000) as f64 / 10000.0;
        let name: String = format!("C{}", i);
        let c = Compound {
            name: name,
            benefits: vec![b1, b2],
            risks: vec![r1, r2],
        };
        compounds.push(c);
    }
    compounds
}

fn next_lcg(state: u64) -> u64 {
    const A: u64 = 1103515245;
    const C: u64 = 12345;
    state.wrapping_mul(A).wrapping_add(C)
}

struct Compound {
    name: String,
    benefits: Vec<f64>,
    risks: Vec<f64>,
}

fn calc_weighted_benefit(c: &Compound, weight: f64) -> Vec<f64> {
    let mut result: Vec<f64> = Vec::with_capacity(c.benefits.len());
    for val in &c.benefits {
        result.push(val * weight);
    }
    result
}

fn calc_weighted_risk(c: &Compound, weight: f64) -> f64 {
    let mut sum: f64 = 0.0;
    for val in &c.risks {
        sum += val;
    }
    sum * weight
}

fn format_ratio(r: f64) -> String {
    format!("{}", r)
}

fn find_top(compounds: Vec<Compound>, top_n: usize) -> Vec<(String, f64, f64, f64)> {
    let mut items: Vec<(String, f64, f64, f64)> = Vec::new();
    if compounds.is_empty() {
        return items;
    }
    let mut pre_filtered: Vec<usize> = (0..compounds.len()).collect();
    pre_filtered.sort_by(|&a, &b| {
        let sa: f64 = compounds[a].benefits.iter().sum::<f64>() - compounds[a].risks.iter().sum::<f64>();
        let sb: f64 = compounds[b].benefits.iter().sum::<f64>() - compounds[b].risks.iter().sum::<f64>();
        sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
    });
    let limit: usize = std::cmp::min(40, pre_filtered.len());
    pre_filtered.truncate(limit);

    let ratios = vec![vec![0.2, 0.4, 0.4], vec![0.33, 0.33, 0.34]];
    for ii in 0..pre_filtered.len() {
        for jj in (ii + 1)..pre_filtered.len() {
            for kk in (jj + 1)..pre_filtered.len() {
                let a = &compounds[pre_filtered[ii]];
                let b = &compounds[pre_filtered[jj]];
                let c = &compounds[pre_filtered[kk]];
                for r in &ratios {
                    let ri = r[0];
                    let rj = r[1];
                    let rk = r[2];
                    let bua = (a.benefits[0] * ri) + (b.benefits[0] * rj) + (c.benefits[0] * rk);
                    let ruba = (a.risks[0] * ri) + (b.risks[0] * rj) + (c.risks[0] * rk);
                    let b_total = bua + (a.benefits[1] * ri) + (b.benefits[1] * rj) + (c.benefits[1] * rk);
                    let r_total = ruba + (a.risks[1] * ri) + (b.risks[1] * rj) + (c.risks[1] * rk);
                    let s: f64 = b_total - r_total;
                    let name: String = format!(
                        "{}:{} {}:{} {}:{}",
                        a.name, ri, b.name, rj, c.name, rk
                    );
                    items.push((name, b_total, r_total, s));
                }
            }
        }
    }
    items.sort_by(|ia, ib| ib.3.partial_cmp(&ia.3).unwrap_or(std::cmp::Ordering::Equal));
    items.truncate(top_n);
    items
}

fn sort_and_print_results(results: &mut Vec<HypothResultDef>, label: &str) {
    results.sort_by(|a, b| {
        b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal)
    });
    let limit: usize = std::cmp::min(results.len(), 3);
    println!("{}", label);
    for i in 0..limit {
        let item = &results[i];
        let r_str: String = item.name.clone();
        println!(
            "{} | B:{} R:{} S:{}",
            r_str, item.benefit, item.risk, item.score
        );
    }
}

struct HypothResultDef {
    name: String,
    ratios: Vec<f64>,
    benefit: f64,
    risk: f64,
    score: f64,
}
