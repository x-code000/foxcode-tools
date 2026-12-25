// Quad engine: polynomial <-> companion matrix <-> signed L-system <-> constraints
use std::env;
fn main(){
    let args:Vec<i64>=env::args().skip(1).map(|s|s.parse().expect("integer coefficients")).collect();
    assert!(args.len()==3||args.len()==4,"usage: quad_engine 1 c1 c2 [c3]  for x^n + c1 x^(n-1)+...");
    assert_eq!(args[0],1,"monic polynomial required");
    let n=args.len()-1; let c=&args[1..];
    println!("Polynomial degree {} coefficients {:?}",n,args);
    println!("Companion matrix:");
    for i in 0..n{
        for j in 0..n{
            let v=if i==0{-c[j]}else if j==i-1{1}else{0};
            print!("{} ",v);
        } println!();
    }
    // letters 0..n-1, inverse = x+n
    let mut rules:Vec<Vec<u8>>=Vec::new();
    for i in 0..n-1{rules.push(vec![(i+1)as u8]);}
    let mut last:Vec<u8>=Vec::new();
    for j in 0..n{
        let coef=-c[n-1-j]; let letter=j as u8;
        for _ in 0..coef.abs(){last.push(if coef>=0{letter}else{letter+n as u8});}
    }
    if last.is_empty(){last.push(n as u8);} // placeholder inverse of A, cancels in context
    rules.push(last);
    let name=|x:u8|if (x as usize)<n{(b'A'+x)as char}else{(b'a'+x-n as u8)as char};
    println!("Signed L-system:");
    for i in 0..n{println!("  {} -> {}",name(i as u8),rules[i].iter().map(|&x|name(x)).collect::<String>());}
    let inv=|r:&Vec<u8>|r.iter().rev().map(|&x|if (x as usize)<n{x+n as u8}else{x-n as u8}).collect::<Vec<u8>>();
    let mut all=rules.clone();for r in &rules{all.push(inv(r));}
    let mut cur:Vec<u8>=vec![0];let mut lengths=vec![1i64];let mut amount=0usize;
    for _ in 0..12{
        let mut next:Vec<u8>=Vec::new();
        for &ch in &cur{for &d in &all[ch as usize]{
            if next.last().map_or(false,|&l|l==(d+n as u8)%(2*n as u8)){next.pop();amount+=2;}else{next.push(d);}
        }}
        cur=next;lengths.push(cur.len() as i64);
    }
    println!("Lengths: {:?}",lengths);
    println!("Cancellation amount: {}",amount);
    println!("Constraint recurrence: a(k) = {}",(0..n).map(|j|format!("({})*a(k-{})",-c[j],j+1)).collect::<Vec<_>>().join(" + "));
    let mut ok=true;
    for k in n..lengths.len(){
        let pred:i64=(0..n).map(|j|-c[j]*lengths[k-j-1]).sum();
        if pred!=lengths[k]{ok=false;println!("  deviation at k={}: actual {} predicted {}",k,lengths[k],pred);}
    }
    println!("Certificate: {}",if ok{"PASS lengths satisfy recurrence"}else{"DEVIATION measured (cancellation effect)"});
}
