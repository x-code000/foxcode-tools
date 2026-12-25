// Signed L-system engine: symbols 0=A,1=B,2=a,3=b (inverse = x^2)
use std::collections::HashSet;
fn inv_rule(r:&[u8])->Vec<u8>{r.iter().rev().map(|x|x^2).collect()}
fn main(){
    let mut words:Vec<Vec<u8>>=Vec::new();
    for len in 2..=3usize{for mut n in 0..4usize.pow(len as u32){let mut w=vec![0u8;len];for i in (0..len).rev(){w[i]=(n%4)as u8;n/=4;}words.push(w);}}
    let mut seen:HashSet<Vec<usize>>=HashSet::new();
    for wa in &words{for wb in &words{
        if !wa.iter().chain(wb).any(|x|*x>=2){continue;}
        let rules=[wa.clone(),wb.clone(),inv_rule(wa),inv_rule(wb)];
        let mut cur:Vec<u8>=vec![0];let mut lengths=vec![1usize];let mut defect=0usize;
        for _ in 0..14{
            let mut next:Vec<u8>=Vec::with_capacity(cur.len()*3);
            for &c in &cur{for &d in &rules[c as usize]{
                if next.last().map_or(false,|&l|l==d^2){next.pop();defect+=2;}else{next.push(d);}
            }}
            cur=next;lengths.push(cur.len());if cur.len()>500000{break;}
        }
        if lengths.len()<15||*lengths.last().unwrap()<100||defect==0{continue;}
        if !seen.insert(lengths.clone()){continue;}
        let name=|w:&Vec<u8>|w.iter().map(|x|b"ABab"[*x as usize]as char).collect::<String>();
        println!("{},{},{},{}",name(wa),name(wb),lengths.iter().map(|x|x.to_string()).collect::<Vec<_>>().join(" "),defect);
    }}
}
