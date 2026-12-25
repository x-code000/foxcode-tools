// Permutation L-statistic: encode adjacent rises as A and falls as a,
// then measure free-group cancellation amount and reduced length.
use std::env;
fn statistic(p:&[usize])->(usize,usize){
    let mut stack:Vec<u8>=Vec::new();let mut amount=0usize;
    for w in p.windows(2){
        let c=if w[0]<w[1]{0u8}else{1u8}; // 0=A rise, 1=a fall (inverses)
        if stack.last().map_or(false,|&l|l==c^1){stack.pop();amount+=2;}else{stack.push(c);}
    }
    (amount,stack.len())
}
fn next_perm(p:&mut [usize])->bool{
    let n=p.len();if n<2{return false;}
    let mut i=n-2;while p[i]>=p[i+1]{if i==0{return false;}i-=1;}
    let mut j=n-1;while p[j]<=p[i]{j-=1;}
    p.swap(i,j);p[i+1..].reverse();true
}
fn main(){
    let n:usize=env::args().nth(1).and_then(|s|s.parse().ok()).unwrap_or(4);
    let mut p:Vec<usize>=(1..=n).collect();
    loop{
        let (amount,reduced)=statistic(&p);
        println!("{:?} => cancellation {}, reduced {}",p,amount,reduced);
        if !next_perm(&mut p){break;}
    }
}
