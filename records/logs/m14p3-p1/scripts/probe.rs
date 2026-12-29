#![allow(dead_code)]
mod after_p;
mod after { use super::after_p::*;
  pub fn f(n:&str,x:f64,y:f64)->f64{ match n {"exp"=>exp(x),"ln"=>ln(x),"log10"=>log10(x),"log2"=>log2(x),"pow"=>power(x,y),"ln1p"=>Growth::new(x).logarithm(),"at"=>Growth::new(x).at(y),"less"=>Growth::new(x).less_one(y),
  "sinh"=>sinh(x),"cosh"=>cosh(x),"tanh"=>tanh(x),"asinh"=>asinh(x),"acosh"=>acosh(x),"atanh"=>atanh(x),"geo"=>{let mut p=Product::new();p.take(x);p.take(y);p.mean()},_=>panic!()} } }
mod before_p;
mod before { use super::before_p::*;
  pub fn f(n:&str,x:f64,y:f64)->f64{ match n {"exp"=>x.exp(),"ln"=>x.ln(),"log10"=>x.log10(),"log2"=>x.log2(),"pow"=>x.powf(y),"ln1p"=>x.ln_1p(),"at"=>(y*x.ln_1p()).exp(),"less"=>(y*x.ln_1p()).exp_m1(),
  "sinh"=>sinh(x),"cosh"=>cosh(x),"tanh"=>tanh(x),"asinh"=>asinh(x),"acosh"=>acosh(x),"atanh"=>atanh(x),"geo"=>{let mut p=Product::new();p.take(x);p.take(y);p.mean()},_=>panic!()} } }
mod raw;
fn p2(v:f64)->f64{let k=v.floor();f64::from_bits(((k as i64+1023) as u64)<<52)*(1.0+(v-k))}
struct R(u64);
impl R{ fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0} fn u(&mut self)->f64{(self.n()>>11) as f64/(1u64<<53) as f64} fn r(&mut self,a:f64,b:f64)->f64{a+self.u()*(b-a)}
 fn any(&mut self)->f64{ loop{ let x=f64::from_bits(self.n()>>1); if x.is_finite()&&x>0.0 {return x;} } }
 fn two(&mut self,m:u64)->f64{ (self.n()%(m*100)+1) as f64/100.0 } fn whole(&mut self,m:u64)->f64{ (self.n()%m+1) as f64 } }
fn inputs(n:usize,mut go:impl FnMut(&str,&str,f64,f64)){
 let mut r=R(0x9e3779b97f4a7c15);
 for _ in 0..n {
  let s=if r.n()&1==0 {1.0}else{-1.0};
  go("exp","random",r.r(-700.0,700.0),0.0); go("exp","whole",s*(r.n()%700) as f64,0.0); go("exp","two",s*r.two(700),0.0); go("exp","ends",if s>0.0{r.r(700.0,711.0)}else{r.r(-746.0,-700.0)},0.0); go("exp","near0",s*p2(r.r(-60.0,0.0)),0.0);
  for f in ["ln","log10","log2"]{ go(f,"random",r.any(),0.0); go(f,"whole",r.whole(1000000),0.0); go(f,"two",r.two(10000),0.0); go(f,"near1",1.0+s*p2(r.r(-53.0,-1.0)),0.0); go(f,"ends",if s>0.0{f64::from_bits(r.n()>>12)}else{f64::MAX*r.r(0.1,1.0)},0.0);}
  go("pow","random",r.r(0.0,1000.0),r.r(-100.0,100.0)); go("pow","whole",r.whole(1000),s*(r.n()%100) as f64); go("pow","two",r.two(1000),r.two(20)*s); go("pow","rate",1.0+r.two(20)/100.0,s*(r.n()%480) as f64);
  let b=r.any(); go("pow","ends",b,(if s>0.0{r.r(-1074.0,-1000.0)}else{r.r(1000.0,1023.9)})/after::f("log2",b,0.0));
  for f in ["at","less"]{ go(f,"rate",r.two(30)/100.0,s*(r.n()%480) as f64); go(f,"month",r.two(30)/1200.0,s*(r.n()%480) as f64); go(f,"tiny",s*p2(r.r(-50.0,-7.0)),r.r(-500.0,500.0)); go(f,"below0",-r.r(0.0,0.999),r.r(-60.0,60.0));}
  go("ln1p","rate",r.two(30)/100.0,0.0); go("ln1p","tiny",s*p2(r.r(-60.0,-1.0)),0.0); go("ln1p","below0",-r.r(0.0,1.0),0.0);
  go("sinh","random",r.r(-30.0,30.0),0.0);go("cosh","random",r.r(-700.0,700.0),0.0);go("tanh","random",r.r(-5.0,5.0),0.0);go("asinh","random",r.r(-50.0,50.0),0.0);go("acosh","random",r.r(1.0,50.0),0.0);go("atanh","random",r.r(-1.0,1.0),0.0);go("asinh","near0",s*p2(r.r(-27.0,0.0)),0.0);go("atanh","near0",s*p2(r.r(-27.0,-0.1)),0.0);go("acosh","near1",1.0+p2(r.r(-52.0,0.0)),0.0);go("geo","any",r.any(),r.any());go("geo","two",r.two(100),r.two(100));
 }}
fn main(){ let a:Vec<String>=std::env::args().collect(); let n:usize=a[2].parse().unwrap();
 if a[1]=="list" { let mut o=String::new(); inputs(n,|f,k,x,y|{ use std::fmt::Write; let w=raw::raw(f,x,y).map_or("- - -".to_string(),|t|format!("{:016x} {:016x} {}",t.0.to_bits(),t.1.to_bits(),t.2)); writeln!(o,"{f} {k} {:016x} {:016x} {:016x} {:016x} {w}",x.to_bits(),y.to_bits(),before::f(f,x,y).to_bits(),after::f(f,x,y).to_bits()).unwrap();}); print!("{o}"); }
 if a[1]=="sum" { use std::collections::BTreeMap; let mut m:BTreeMap<String,(u64,u64,u64,u64)>=BTreeMap::new();
  inputs(n,|f,k,x,y|{ let e=m.entry(f.to_string()).or_insert((0,0xcbf29ce484222325,0xcbf29ce484222325,0)); let (p,q)=(before::f(f,x,y).to_bits(),after::f(f,x,y).to_bits()); e.0+=1; e.1=(e.1^p).wrapping_mul(0x100000001b3); e.2=(e.2^q).wrapping_mul(0x100000001b3); e.3+=u64::from(p!=q); let _=k;});
  for (k,v) in m { println!("{k} read {} before {:016x} after {:016x} moved {}",v.0,v.1,v.2,v.3); } }
 if a[1]=="moved" { inputs(n,|f,_,x,y| if ["sinh","cosh","tanh","asinh","acosh","atanh","geo"].contains(&f) { let (p,q)=(before::f(f,x,y),after::f(f,x,y)); if p.to_bits()!=q.to_bits() { println!("{f} {x:e} {y:e} before {p:e} after {q:e}"); } }); }
 if a[1]=="disc" { let t=std::time::Instant::now(); let mut d=after_p::Discounts::new(0.00001); let mut s=0.0; for _ in 0..n {s+=d.next();} println!("running discount {} ns {s}",t.elapsed().as_nanos() as f64/n as f64); let g=after_p::Growth::new(0.00001); let mut d=after_p::Discounts::new(0.00001); let mut off=0; for i in 1..=n { off+=usize::from(d.next()!=g.at(-(i as f64))); } println!("of {n} running discounts, not the one worked by itself: {off}"); }
 if a[1]=="time" { let mut r=R(77); let v:Vec<(f64,f64)>=(0..n).map(|_|(r.r(0.01,20.0),r.r(-20.0,20.0))).collect(); for f in ["exp","ln","log10","log2","pow","at","less"]{ for (w,g) in [("before",before::f as fn(&str,f64,f64)->f64),("after",after::f)]{ let t=std::time::Instant::now(); let mut s=0.0; for &(x,y) in &v{ s+=g(f,x,y);} println!("{f} {w} {:.0} ns {}",t.elapsed().as_nanos() as f64/n as f64,s.is_nan()); } } }
}
