"""Writes 0076.txt. Usage: gen-cases.py <out>, retag2.txt in its directory. A line under a function: tag or -, formula, inputs after ' || '."""
import re, sys, collections
S = '''
EXP
- EXP(0) ; EXP(1) ; EXP(-1) ; EXP(0.05) ; EXP(12.34) ; EXP(709.78) ; EXP(710) ; EXP(-800) ; EXP("2") ; EXP("x") ; EXP($1) || #N/A
A7-below-2E-308 EXP(-745) ; EXP(-709)
LN
- LN(1) ; LN(2) ; LN(10) ; LN(1234.56) ; LN(0) ; LN(-1) ; LN(1E300) ; LN(1E-300) ; LN(1.0001) ; LN("x") ; LN($1) || #DIV/0!
LOG10
- LOG10(1) ; LOG10(1000) ; LOG10(1E15) ; LOG10(0.001) ; LOG10(2) ; LOG10(1234.56) ; LOG10(0) ; LOG10(-10) ; LOG10(1E300) ; LOG10(1E-300)
LOG
- LOG(100) ; LOG(1234.56) ; LOG(1000) ; LOG(1,7) ; LOG(0) ; LOG(8,0) ; LOG(8,1) ; LOG(8,-2) ; LOG(1234.56,12.5) ; LOG(1E300,3)
A3-log-base LOG(1000,10) ; LOG(1000000,10) ; LOG(8,2) ; LOG(536870912,2) ; LOG(0.125,2) ; LOG(81,3) ; LOG(125,5) ; LOG(4,16)
POWER
A8-exact-base POWER(1024,30) ; POWER(0.25,40)
- POWER(2,10) ; POWER(10,15) ; POWER(-3,3) ; POWER(2.25,0.5) ; POWER(4,-1) ; POWER(5,0) ; POWER(1.05,12) ; POWER(1.01,360) ; POWER(12.34,5.67) ; POWER(0.5,1000) ; POWER(10,308) ; POWER(2,1024) ; POWER(-2,0.5) ; POWER(-2,51) 
A7-below-2E-308 POWER(2,-1074) ; POWER(10,-310)
E1-half-least POWER(2,-1075)
F6-square-on-middle POWER(2424249,2.5) ; POWER(2424249,1.5)
A4-negative-root POWER(-8,1/3) ; POWER(-27,1/3) ; POWER(-32,0.2)
E3-square-far-down POWER($1,2.5) || 3.245969045315298e-129
G2-zero-sign POWER(-1*0,3) ; POWER(-1*0,-3)
^
- 2^10 ; 10^15 ; (-3)^3 ; 2^3^2 ; -2^2 ; 0^0 ; 0^-1 ; 1.05^12 ; $1^$2 || 2.25|0.5 ; $1^$2 || "3"|2 ; $1^$2 || #N/A|2 ; 7^-1 ; 1.0001^10000 ; 10^400
A4-negative-root (-8)^(1/3)
A7-below-2E-308 2^-1050
F6-square-on-middle 2424249^2.5
PV
- PV(0.05,10,-100) ; PV(0.08/12,240,500) ; PV(0.05,10,-100,1000,1) ; PV(0,12,-100) ; PV(0.05,0,-100,50) ; PV(0.05,"x",-100) ; PV(-0.5,3,-100)
A2-small-rate PV(1E-9,12,-100) ; PV(0.000001,360,-1500.25)
A2-long-term PV(0.05,600,-100) ; PV(0.0001,10000,-100)
A2-part-term PV(0.05,10.5,-100)
FV
- FV(0.06/12,10,-200,-500,1) ; FV(0.05,10,-100) ; FV(0.12/12,12,-1000) ; FV(0,12,-100,-50) ; FV(0.05,0,-100,-50) ; FV(0.05,10,TRUE) ; FV(-0.5,3,-100)
A2-small-rate FV(1E-9,12,-100) ; FV(0.000001,360,-1500.25)
A2-long-term FV(0.05,600,-100) ; FV(0.0001,10000,-100)
A2-part-term FV(0.05,10.5,-100)
PMT
- PMT(0.08/12,10,10000) ; PMT(0.08/12,10,10000,0,1) ; PMT(0.06/12,216,0,50000) ; PMT(0,10,1000) ; PMT(0.05,0,1000) ; PMT(0.05,360,250000)
A2-small-rate PMT(1E-9,12,1000)
NPER
- NPER(0.12/12,-100,-1000,10000,1) ; NPER(0.12/12,-100,-1000,10000) ; NPER(0.12/12,-100,-1000) ; NPER(0,-100,1000) ; NPER(0,0,100) ; NPER(0.05,-10,1000) ; NPER(-1,-100,1000)
A2-small-rate NPER(1E-9,-100,1000) ; NPER(0.000001,-100,25000.75)
IPMT
- IPMT(0.1/12,1,36,8000) ; IPMT(0.1,3,3,8000) ; IPMT(0.05,13,12,1000) ; IPMT(0.05,1,12,1000,0,1) ; IPMT(0.05,7,12,1000,0,1) ; IPMT(0,3,12,1000)
PPMT
- PPMT(0.1/12,1,24,2000) ; PPMT(0.08,10,10,200000) ; PPMT(0.05,0,12,1000) ; PPMT(0.05,1,12,1000,0,1) ; PPMT(0.05,7,12,1000,0,1) ; PPMT(0,3,12,1000)
NPV
- NPV(0.1,-10000,3000,4200,6800) ; NPV(0.08,8000,9200,10000,12000,14500) ; NPV(0,1,2,3) ; NPV(0.05,$1:$4) || 10.25|20.5||30.75 ; NPV(0.05,"x")
A2-small-rate NPV(1E-9,100,200,300) ; NPV(0.000001,100.25,200.5)
H1-near-the-middle NPV($1,0,0,0,0,1E300) || 5.2656145834278593e+64
L3-near-1E308 NPV(-0.5,1E308,1E308)
H1-discount-at-half-least NPV(8796093022207,#1:1.25) || HALF
IRR
- IRR($1:$6) || -70000|12000|15000|18000|21000|26000 ; IRR($1:$5) || -70000|12000|15000|18000|21000 ; IRR($1:$3,-0.1) || -70000|12000|15000 ; IRR($1:$3) || 1|2|3 ; IRR($1:$3) || -100|50|60.5
I5-guess-beside-1 IRR($1:$3,$4) || -100|60|60|-0.9999999999999999
D2-far-apart-1E308 IRR($1:$2) || -1E308|1E308
RATE
- RATE(48,-200,8000) ; RATE(12,-88.85,1000) ; RATE(10,-100,700,0,1) ; RATE(1,0,-100,51,0,-0.4) ; RATE(0,-200,8000)
I5-guess-beside-1 RATE($1,$2,$3,$4,$5,$6) || 48|-200|8000|0|0|-0.9999999999999999
Q9-near-1 RATE(12,-4930.62,19114.61,5000,0,-0.99) ; RATE(1,0,-100,49,0,-0.4) ; RATE(1,-1,100,-1,0,-0.9)
Q9-no-root RATE($1,$2,$3,$4,$5,$6) || 2|230|100|-230|0|-0.9999999999
R3-within-2E-7 RATE(1,0,-100,0.0000019,0,-0.9999999) ; RATE($1,$2,$3,$4,$5,$6) || 3|100|-1E20|-100|0|-0.9999999999999999
R5-double-root RATE(2,-8,16,9,0,-0.7) ; RATE(2,-160,64,260,0,0.3)
R5-amount-lost RATE($1,$2,$3,$4,$5,$6) || 1|-1.97|-3.8546943414985435E-13|1.9700000000000533|0|-0.9981353420693326
S1-near-roots RATE($1,$2,$3,$4,$5,$6) || 2|-600.0000347749481|900.0001043248444|700.0000347749481|0|-0.6667
S1-lost-refused RATE($1,$2,$3,$4,$5,$6) || 1|6.767650188704712|-1.6974602201137456E-08|-6.767650182471437|0|-0.846462713233505
S2-amount-lost RATE($1,$2,$3,$4,$5,$6) || 1|782342.4807041663|-5.459894911324844E-10|-782342.4807041655|0|0.4757717898047935
W1-long-term RATE($1,$2,$3,$4,$5,$6) || 400|-0.029063|0.27892202581679004|448193000000000|0|0.0816 ; RATE($1,$2,$3,$4) || 240|0|-0.1163470997962509|1000000000
SLN
- SLN(30000,7500,10) ; SLN(1234.56,100.1,7) ; SLN(1,2,3) ; SLN("x",1,1) ; SLN($1,1,1) || #N/A
J4-logical-number SLN(TRUE,0,2)
C-life-0 SLN(30000,7500,0)
C-life-below-0 SLN(30000,7500,-10)
C-empty-argument SLN(30000,,10)
L3-near-1E308 SLN(1E308,-1E308,1)
C-error-order SLN($1,$2,1) || #N/A|#DIV/0! ; SLN($1,1,$2) || #DIV/0!|#N/A
SYD
J2-standard SYD(30000,7500,10,1) ; SYD(30000,7500,10,10) ; SYD(1234.56,100.1,7,3) ; SYD(100,200,5,1)
J5-part-period SYD(30000,7500,10,1.5) ; SYD(30000,7500,9.5,2)
J5-period-range SYD(30000,7500,10,0) ; SYD(30000,7500,10,0.5) ; SYD(30000,7500,10,11)
C-life-0 SYD(30000,7500,0,1)
C-life-below-0 SYD(30000,7500,-10,1)
- SYD("x",1,5,1) ; SYD(1,1,5,$1) || #DIV/0!
L3-near-1E308 SYD(1E308,0,3,1)
C-error-order SYD($1,1,5,$2) || #N/A|#DIV/0!
J4-logical-number SYD(30000,7500,TRUE,1)
DB
- DB(1000000,100000,6,1,7) ; DB(1000000,100000,6,2,7) ; DB(1000000,100000,6,6,7) ; DB(1000000,100000,6,7,7) ; DB(10000,1000,5,1) ; DB(10000,1000,5,5) ; DB(1234.56,100.1,7,3) ; DB(1000,0,5,1) ; DB(1000,0,5,2) ; DB("x",1,5,1) ; DB(1,1,5,$1) || #N/A
J2-standard DB(-1,1,5,1) ; DB(1000,-1,5,1) ; DB(1000,100,-5,1) ; DB(1000,100,5,-1) ; DB(1000,100,5,1,0) ; DB(1000,100,5,1,13)
J5-part-period DB(1000,100,5,1.9) ; DB(1000,100,5,2,7.9) ; DB(1000,100,5.5,5)
C-db-period DB(1000,100,5,0) ; DB(1000,100,5,0.5) ; DB(1000,100,5,6) ; DB(1000,100,5,7) ; DB(1000,100,5,7,6)
C-life-0 DB(1000,100,0,1) ; DB(0,100,5,1)
J5-salvage-above-cost DB(1000,2000,5,1)
K2-db-half DB(2000,1999,1,1) ; DB(1000,999.5,1,1) ; DB(1000,998.5,1,1)
C-empty-argument DB(1000,100,5,1,)
C-error-order DB($1,1,5,$2) || #N/A|#DIV/0!
J4-logical-number DB(1000,100,TRUE,1)
DDB
- DDB(2400,300,3650,1) ; DDB(2400,300,120,1,2) ; DDB(2400,300,10,1,2) ; DDB(2400,300,10,2,1.5) ; DDB(2400,300,10,10) ; DDB(1234.56,100.1,7,3) ; DDB(1000,0,1,1) ; DDB(2400,2000,10,3) ; DDB("x",1,5,1) ; DDB(1,1,5,$1) || #N/A
J2-standard DDB(-1,0,5,1) ; DDB(0,0,5,1) ; DDB(1000,-1,5,1) ; DDB(1000,100,0,1) ; DDB(1000,100,5,0) ; DDB(1000,100,5,1,0)
J5-part-period DDB(2400,300,10,1.5) ; DDB(2400,300,9.5,2)
C-ddb-period DDB(1000,100,5,0.5) ; DDB(1000,100,5,6)
J5-salvage-above-cost DDB(1000,2000,5,1)
C-empty-argument DDB(1000,100,5,1,)
C-error-order DDB($1,1,5,$2) || #N/A|#DIV/0!
J4-logical-number DDB(2400,300,TRUE,1)
EFFECT
J2-standard EFFECT(0.0525,4) ; EFFECT(0.1,12) ; EFFECT(0.1,365) ; EFFECT(0.0001,12) ; EFFECT(2.5,1)
- EFFECT(0.1,4.9) ; EFFECT(0,4) ; EFFECT(-0.1,4) ; EFFECT(0.1,0.9) ; EFFECT("x",4) ; EFFECT(0.1,$1) || #N/A
J4-logical EFFECT(TRUE,4) ; EFFECT($1,4) || TRUE
C-huge-count EFFECT(0.1,1E10) ; EFFECT(0.1,1E300)
O3-step-under-doubles EFFECT($1,$2) || 1E-17|1E307
C-error-order EFFECT($1,$2) || #N/A|#DIV/0!
NOMINAL
J2-standard NOMINAL(0.053543,4) ; NOMINAL(0.1,12) ; NOMINAL(0.1,365) ; NOMINAL(0.0001,12) ; NOMINAL(2.5,1)
- NOMINAL(0.1,4.9) ; NOMINAL(0,4) ; NOMINAL(-0.1,4) ; NOMINAL(0.1,0.9) ; NOMINAL("x",4) ; NOMINAL($1,4) || #N/A
J4-logical NOMINAL(TRUE,4) ; NOMINAL(0.1,TRUE)
C-huge-count NOMINAL(0.1,1E10)
C-error-order NOMINAL($1,$2) || #N/A|#DIV/0!
CUMIPMT
- CUMIPMT(0.09/12,360,125000,13,24,0) ; CUMIPMT(0.09/12,360,125000,1,1,0) ; CUMIPMT(0.05,10,1000,1,10,1) ; CUMIPMT(0.05,10,1000,1,1,1) ; CUMIPMT(0,10,1000,1,5,0) ; CUMIPMT(0.05,0,1000,1,1,0) ; CUMIPMT(0.05,10,0,1,5,0) ; CUMIPMT(0.05,10,1000,0,5,0) ; CUMIPMT(0.05,10,1000,5,4,0) ; CUMIPMT(0.05,10,1000,1,5,2) ; CUMIPMT(0.05,10,1000,1,5,0.5) ; CUMIPMT("x",10,1000,1,5,0) ; CUMIPMT(0.05,10,$1,1,5,0) || #N/A
J3-long-loan CUMIPMT(0.0001,3600,125000,1,3600,0) ; CUMIPMT(0.000001,360,125000,1,360,0)
J3-dear-loan CUMIPMT(0.5,360,125000,300,360,0) ; CUMIPMT(3,24,1000,1,24,1)
J2-standard CUMIPMT(0.05,10.9,1000,1,10,0) ; CUMIPMT(0.05,0.5,1000,1,1,0)
J5-part-period CUMIPMT(0.05,10,1000,1.9,5.9,0)
C-end-above-nper CUMIPMT(0.05,10,1000,1,11,0)
J4-logical CUMIPMT(TRUE,10,1000,1,5,0) ; CUMIPMT(0.05,10,1000,1,5,TRUE)
C-empty-argument CUMIPMT(0.05,10,1000,1,5,)
C-error-order CUMIPMT($1,10,$2,1,5,0) || #N/A|#DIV/0!
L3-near-1E308 CUMIPMT(0.5,10,1E308,1,10,0)
CUMPRINC
- CUMPRINC(0.09/12,360,125000,13,24,0) ; CUMPRINC(0.09/12,360,125000,1,1,0) ; CUMPRINC(0.05,10,1000,1,10,1) ; CUMPRINC(0.05,10,1000,1,1,1) ; CUMPRINC(0,10,1000,1,5,0) ; CUMPRINC(0.05,10,-1,1,5,0) ; CUMPRINC(0.05,10,1000,5,4,0) ; CUMPRINC(0.05,10,1000,1,5,1.5) ; CUMPRINC("x",10,1000,1,5,0)
J3-long-loan CUMPRINC(0.0001,3600,125000,1,3600,0)
J3-dear-loan CUMPRINC(0.5,360,125000,300,360,0)
J2-standard CUMPRINC(0.05,10.9,1000,1,10,0)
J5-part-period CUMPRINC(0.05,10,1000,1.9,5.9,0)
C-end-above-nper CUMPRINC(0.05,10,1000,1,11,0)
J4-logical CUMPRINC(0.05,10,TRUE,1,1,0)
C-empty-argument CUMPRINC(0.05,10,1000,1,5,)
C-error-order CUMPRINC($1,10,$2,1,5,0) || #N/A|#DIV/0!
ISPMT
C-ispmt-formula ISPMT(0.1/12,1,36,8000000) ; ISPMT(0.1,1,3,8000000) ; ISPMT(0.05,3,3,1000) ; ISPMT(0.0525,0,12,1234.56)
J5-part-period ISPMT(0.05,1.5,3,1000) ; ISPMT(0.05,1,3.5,1000)
J5-period-range ISPMT(0.05,4,3,1000) ; ISPMT(0.05,-1,3,1000)
J4-logical-number ISPMT(TRUE,1,3,1000)
C-life-0 ISPMT(0.05,1,0,1000)
- ISPMT("x",1,3,1000) ; ISPMT(0.05,$1,3,1000) || #N/A
C-error-order ISPMT($1,1,3,$2) || #N/A|#DIV/0!
MIRR
J2-standard MIRR($1:$6,0.1,0.12) || -120000|39000|30000|21000|37000|46000 ; MIRR($1:$4,0.1,0.12) || -120000|39000|30000|21000 ; MIRR($1:$6,0.1,0.14) || -120000|39000|30000|21000|37000|46000 ; MIRR($1:$5,0.05,0.07) || -100.25|0|50.5|"x"|75.75
- MIRR($1:$3,0.1,0.1) || 1|2|3 ; MIRR($1:$3,0.1,0.1) || -1|-2|-3 ; MIRR($1:$2,"x",0.1) || -1|2 ; MIRR($1:$3,0.1,0.1) || -1|#N/A|3
J9-rate-1 MIRR($1:$3,-1,0.1) || -100|60|60 ; MIRR($1:$3,0.1,-1) || -100|60|60
J9-below-1 MIRR($1:$3,-1.5,0.1) || -100|60|60 ; MIRR($1:$2,0.1,-1.5) || -100|60 ; MIRR($1:$4,0.1,-3) || -100|0|0|110
O6-whole-below-0 MIRR($1:$4,0.1,-1.5) || -100|0|50|10 ; MIRR($1:$4,0.1,-1.1) || -100|0|110|0
N2-cancel MIRR($1:$3,0.1,-2) || -100|60|60
L1-long-flow MIRR(#1:1.300,0.1,0.9) || LONG
J4-logical-number MIRR($1:$2,TRUE,0) || -100|60
L3-near-1E308 MIRR($1:$3,0.1,0.1) || -1E308|1E308|1E308
C-error-order MIRR($1:$2,$3,0.1) || -1|#N/A|#DIV/0!
M1-long-below-1 MIRR(#1:1.300,0.1,-1.1) || EARLY
XNPV
J2-standard XNPV(0.09,$1:$5,@1:@5) || -10000|2750|4250|3250|2750;39448|39508|39751|39859|39904 ; XNPV(0.0525,$1:$3,@1:@3) || -100.25|60.5|70.75;45000|45365|45731
J6-rate-0-or-below XNPV(0,$1:$2,@1:@2) || -100|110;45000|45365 ; XNPV(-0.5,$1:$2,@1:@2) || -100|110;45000|45365 ; XNPV(-1,$1:$2,@1:@2) || -100|110;45000|45365 ; XNPV(-2,$1:$2,@1:@2) || -100|110;45000|45365
- XNPV(0.1,$1:$3,@1:@2) || -100|60|60;45000|45365 ; XNPV(0.1,$1:$2,@1:@2) || -100|110;45000|44999 ; XNPV(0.1,$1:$2,@1:@2) || -100|110;45000|-1 ; XNPV(0.1,$1:$2,@1:@2) || -100|110;45000|2958466 ; XNPV(0.1,$1:$2,@1:@2) || -100|110;45000.9|45365.1 ; XNPV("x",$1:$2,@1:@2) || -100|110;45000|45365
J7-empty-cell XNPV(0.1,$1:$3,@1:@3) || -100||110;45000|45100|45365 ; XNPV(0.1,$1:$3,@1:@3) || -100|50|110;45000||45365
C-not-a-number XNPV(0.1,$1:$3,@1:@3) || -100|"x"|110;45000|45100|45365 ; XNPV(0.1,$1:$3,@1:@3) || -100|TRUE|110;45000|45100|45365
C-area-error XNPV(0.1,$1:$2,@1:@2) || -100|#N/A;45000|45365
J8-one-sign XNPV(0.1,$1:$2,@1:@2) || 100|110;45000|45365 ; XNPV(0.1,$1:$1,@1:@1) || 100;45000
J4-logical XNPV(TRUE,$1:$2,@1:@2) || -100|110;45000|45365
C-error-order XNPV($3,$1:$2,@1:@2) || -100|#N/A|#DIV/0!;45000|45365
DCOUNTA
- DCOUNTA(DB,"Qty",CA) ; DCOUNTA(DB,"Item",CA) ; DCOUNTA(DB,2,CN) ; DCOUNTA(DB,"none",CA) ; DCOUNTA(DB,,CA) ; DCOUNTA(DB,9,CA)
N1-empty-text-or-error DCOUNTA(DB,"Mix",CX)
DGET
- DGET(DB,"Qty",CB) ; DGET(DB,"Qty",CA) ; DGET(DB,"Qty",CN) ; DGET(DB,"Item",CB) ; DGET(DB,"none",CB)
N4-empty-field DGET(DB,"Mix",CB)
C-field-left-out DGET(DB,,CB)
C-dget-error DGET(DB,"Err",CB)
DPRODUCT
- DPRODUCT(DB,"Qty",CA) ; DPRODUCT(DB,3,CA) ; DPRODUCT(DB,"Qty",CB) ; DPRODUCT(DB,"Mix",CA)
C-no-number DPRODUCT(DB,"Qty",CN) ; DPRODUCT(DB,"Item",CA)
C-field-left-out DPRODUCT(DB,,CA)
C-area-error DPRODUCT(DB,"Err",CX)
O3-step-past-doubles DPRODUCT(#1:1.4,1,#2:2.2) || BIG
DSTDEV
- DSTDEV(DB,"Qty",CA) ; DSTDEV(DB,"Price",CX) ; DSTDEV(DB,"Mix",CX)
C-no-number DSTDEV(DB,"Qty",CN) ; DSTDEV(DB,"Qty",CB)
C-field-left-out DSTDEV(DB,,CA)
C-area-error DSTDEV(DB,"Err",CX)
O3-step-past-doubles DSTDEV(#1:1.4,1,#2:2.2) || TINY
DSTDEVP
- DSTDEVP(DB,"Qty",CA) ; DSTDEVP(DB,"Price",CX) ; DSTDEVP(DB,"Qty",CB)
C-no-number DSTDEVP(DB,"Qty",CN)
C-field-left-out DSTDEVP(DB,,CA)
O3-step-past-doubles DSTDEVP(#1:1.4,1,#2:2.2) || TINY
DVAR
- DVAR(DB,"Qty",CA) ; DVAR(DB,"Price",CX) ; DVAR(DB,"Mix",CX)
C-no-number DVAR(DB,"Qty",CN) ; DVAR(DB,"Qty",CB)
C-field-left-out DVAR(DB,,CA)
C-area-error DVAR(DB,"Err",CX)
DVARP
- DVARP(DB,"Qty",CA) ; DVARP(DB,"Price",CX) ; DVARP(DB,"Qty",CB)
C-no-number DVARP(DB,"Qty",CN)
C-field-left-out DVARP(DB,,CA)
TYPE
- TYPE(1.5) ; TYPE("a") ; TYPE(TRUE) ; TYPE({1,2}) ; TYPE(1/0) ; TYPE($1) || #N/A ; TYPE($1) || "" ; TYPE($1) || FALSE ; TYPE($1&"") || 5
C-type-empty TYPE($1) || 1|
C-type-empty TYPE($2) || 1|
N5-area-64 TYPE($1:$3) || 1|2|3 ; TYPE(#1:1.3) || -^"a";2;3
N5-area-one TYPE($1:$1) || "a"
ERROR.TYPE
- ERROR.TYPE($1) || #NULL! ; ERROR.TYPE($1) || #DIV/0! ; ERROR.TYPE($1) || #VALUE! ; ERROR.TYPE($1) || #REF! ; ERROR.TYPE($1) || #NAME? ; ERROR.TYPE($1) || #NUM! ; ERROR.TYPE($1) || #N/A ; ERROR.TYPE(1/0) ; ERROR.TYPE(5) ; ERROR.TYPE("x") ; ERROR.TYPE($2) || 1|
C-error-type-area ERROR.TYPE($1:$2) || #N/A|1
ISREF
- ISREF($1) || 1 ; ISREF($1:$3) || 1|2|3 ; ISREF(5) ; ISREF("A1") ; ISREF(1/0) ; ISREF(OFFSET($1,0,1)) || 1|2 ; ISREF(INDIRECT("A1"))
N3-no-sheet ISREF(INDIRECT("Nosheet!A1")) ; ISREF(INDIRECT("nope"))
N7-iferror ISREF(IFERROR($1,0)) || 1
C-isref-plus ISREF(+$1) || 1
C-isref-comma ISREF(($1,$2)) || 1|2
N9-two-arguments ISREF($1,$2) || 1|2
C-isref-if ISREF(IF($1,$2,$3)) || TRUE|1|2
AREAS
- AREAS($1) || 1 ; AREAS($1:$3) || 1|2|3 ; AREAS(($1,$2)) || 1|2 ; AREAS(($1:$2,$3,$4:$5)) || 1|2|3|4|5 ; AREAS(OFFSET($1,0,1)) || 1|2
C-areas-twice AREAS(($1,$1)) || 1
C-areas-value AREAS(INDIRECT("nope")) ; AREAS(INDIRECT("Nosheet!A1"))
N8-space AREAS($1:$3 $2) || 1|2|3
N9-two-arguments AREAS($1,$2) || 1|2
FIXED
- FIXED(1234.567,1) ; FIXED(1234.567,-1) ; FIXED(-1234.567,-1,TRUE) ; FIXED(44.332) ; FIXED(1234567.891) ; FIXED(1234567.891,2,TRUE) ; FIXED(0) ; FIXED(1.005,2) ; FIXED(2.5,0) ; FIXED(-2.5,0) ; FIXED("x") ; FIXED($1) || #N/A ; FIXED(TRUE) ; FIXED("12.5",1) ; FIXED(1234.567,1.9)
C-empty-argument FIXED(1234.567,) ; FIXED(1234.567,1,)
C-most-decimals FIXED(1.5,127) ; FIXED(1.5,128)
C-15-digits FIXED(1/3,20) ; FIXED($1,0) || 123456789012345680 ; FIXED(1E+300,0)
C-rounds-to-0 FIXED(-0.001,2) ; FIXED(-4,-1) ; FIXED(1234,-9)
C-no-commas FIXED(1234.5,1,"TRUE") ; FIXED(1234.5,1,2)
C-error-order FIXED($1,$2) || #N/A|#DIV/0!
DOLLAR
- DOLLAR(1234.567,2) ; DOLLAR(1234.567,-2) ; DOLLAR(0.5) ; DOLLAR(1234567.891) ; DOLLAR("x") ; DOLLAR($1) || #N/A ; DOLLAR(99.888) ; DOLLAR(1234.567,1.9) ; DOLLAR(0)
C-dollar-negative DOLLAR(-1234.567,-2) ; DOLLAR(-0.123,4)
C-empty-argument DOLLAR(1234.567,)
C-most-decimals DOLLAR(1.5,127) ; DOLLAR(1.5,128)
C-15-digits DOLLAR(1/3,20)
C-rounds-to-0 DOLLAR(-0.001,2)
C-error-order DOLLAR($1,$2) || #N/A|#DIV/0!
HOUR
- HOUR("10:30") ; HOUR("6:45 PM") ; HOUR("0:00") ; HOUR("23:59:59") ; HOUR("12:00 AM") ; HOUR("x") ; HOUR($1) || "10:30"
Q2-date-and-time HOUR("2027-03-09 06:30")
Q3-part-past-range HOUR("24:00") ; HOUR("10:60") ; HOUR("25:15")
C-no-such-date HOUR("2027-02-30 10:30")
MINUTE
- MINUTE("10:30") ; MINUTE("6:45 PM") ; MINUTE("23:59:59") ; MINUTE("10:30:15")
Q2-date-and-time MINUTE("2027-03-09 06:30")
Q3-part-past-range MINUTE("24:00") ; MINUTE("10:60") ; MINUTE("25:15")
SECOND
- SECOND("10:30") ; SECOND("10:30:15") ; SECOND("23:59:59") ; SECOND("6:45:07 PM")
Q2-date-and-time SECOND("2027-03-09 06:30:20")
Q3-part-past-range SECOND("24:00:05") ; SECOND("10:60:05")
Q2-second-60 SECOND("10:30:60")
TIMEVALUE
- TIMEVALUE("24:00") ; TIMEVALUE("10:60") ; TIMEVALUE("0:00") ; TIMEVALUE("23:59:59") ; TIMEVALUE("12:00 PM")
Q2-hour-to-99 TIMEVALUE("24:30") ; TIMEVALUE("25:00") ; TIMEVALUE("48:00") ; TIMEVALUE("99:59")
Q2-minute-to-99 TIMEVALUE("10:61") ; TIMEVALUE("10:99") ; TIMEVALUE("23:60")
Q2-two-past-range TIMEVALUE("24:60") ; TIMEVALUE("25:75")
Q2-second-60 TIMEVALUE("10:30:60")
Q2-hour-100 TIMEVALUE("100:00")
Q2-date-and-time TIMEVALUE("2027-03-09 24:00") ; TIMEVALUE("2027-03-09 25:00")
Q2-form-not-read TIMEVALUE("10 PM") ; TIMEVALUE("10:5") ; TIMEVALUE("10:30.5") ; TIMEVALUE("13:00 PM")
C-no-such-date TIMEVALUE("2027-02-30 10:30")
VALUE
Q4-arithmetic-on-time VALUE("10:30") ; "10:30"+0 ; "10:30"*24
INDIRECT
- INDIRECT("RC[1]",FALSE) || 7 ; INDIRECT("R"&ROW()&"C3",FALSE) || 7 ; INDIRECT("R[0]C[2]",0) || 7|8 ; SUM(INDIRECT("RC[1]:RC[3]",FALSE)) || 7|8|9 ; COLUMN(INDIRECT("C28",FALSE)) ; ROW(INDIRECT("R3",FALSE)) ; ROWS(INDIRECT("C3",FALSE)) ; INDIRECT("nope",FALSE) ; INDIRECT("A1",FALSE) ; INDIRECT($1,FALSE) || #N/A ; INDIRECT("RC[1]","x") || 7 ; INDIRECT("rc[1]",FALSE) || 7
D-off-the-sheet INDIRECT("R1048577C1",FALSE) ; INDIRECT("R1C16385",FALSE) ; INDIRECT("R0C1",FALSE)
C-no-wrapping INDIRECT("RC[-2]",FALSE) ; INDIRECT("R[-1048576]C",FALSE)
C-plus-and-zeros INDIRECT("RC[+1]",FALSE) || 7 ; INDIRECT("R"&ROW()&"C03",FALSE) || 7
C-empty-style INDIRECT("RC[1]",) || 7
X-empty-cell-style INDIRECT("RC[1]",$2) || 7|
Q6-mixed-kinds COLUMNS(INDIRECT("R1C4:C5",FALSE)) ; ROWS(INDIRECT("R1C4:C5",FALSE)) ; ROWS(INDIRECT("R1C4:R2",FALSE))
Q8-spaces INDIRECT(" RC[1] ",FALSE) || 7
R2-bracket INDIRECT("3R[1]",FALSE) ; INDIRECT("R[1.5]",FALSE) ; INDIRECT("R[]C1",FALSE)
S3-parentheses ROWS(INDIRECT("(R1C1:R3C1)",FALSE))
S3-spaces-at-colon ROWS(INDIRECT("R1C1 : R3C1",FALSE))
S3-three-forms ROWS(INDIRECT("R1C1:R2C1:R3C1",FALSE))
S3-sheet-each-side ROWS(INDIRECT("SHEET!R1C1:SHEET!R3C1",FALSE))
S3-a1-like ROWS(INDIRECT("(A1:A3)")) ; ROWS(INDIRECT("A1 : A3")) ; ROWS(INDIRECT("A1:A2:A3")) ; ROWS(INDIRECT("SHEET!A1:SHEET!A3"))
Q1-comma SUM(INDIRECT("(C"&ROW()&",D"&ROW()&")")) || 1|2 ; SUM(INDIRECT("C"&ROW()&":D"&ROW()&",E"&ROW())) || 1|2|3 ; SUM(INDIRECT("R1C1,R2C1",FALSE))
O4-file-name INDIRECT("[Book1.xlsx]Data!A1") ; INDIRECT("'[Book1.xlsx]Data'!A1") ; ROWS(INDIRECT("[Book1.xlsx]Data!A1:A3"))
Q7-file-name-no-brackets INDIRECT("Book1.xlsx!A1")
N3-no-sheet ROWS(INDIRECT("Gone!A1:A3")) ; INDIRECT("[1]Data!A1")
TRIMMEAN
I2-mean-on-middle TRIMMEAN($1:$2,0) || 9007199254740991|9007199254740992
STDEV
O3-step-past-doubles STDEV($1:$3) || 1E-170|2E-170|4E-170
PRODUCT
Q11-zero-sign PRODUCT(-1,0) ; PRODUCT(-1,0)&""
O3-step-past-doubles PRODUCT($1:$3) || 1E200|1E200|1E-300
'''
DB = '-^"Item"|"Qty"|"Price"|"Mix"|"Err"||"Item"|"Item"|"Item";"ab"|4|1.25|"x"|1||"ab"|"cd"|"zz";"ab"|7|2.5|3|2|||;"cd"|5|3.75||#N/A|||;"ef"|6|4.05|""|3|||;"gh"|8|5.1|TRUE|4|||'
AREA = {'DB': '#1:5.6', 'CA': '#7:7.2', 'CB': '#8:8.2', 'CN': '#9:9.2', 'CX': '#7:7.3'}   # CX: an empty row takes every record
LONG = '-^-100;' + ';'.join('0' for _ in range(298)) + ';110'
SPECIAL = {'EARLY': '-^-100;110;' + ';'.join('0' for _ in range(298)), 'HALF': '-^' + '0;' * 24 + '1E300', 'LONG': LONG, 'BIG': '-^"v"|"v";1E200|">0";1E200|;1E-300|', 'TINY': '-^"v"|"v";1E-170|">0";2E-170|;4E-170|'}
rows = []; n = collections.Counter(); f = None
for line in S.strip().split('\n'):
    if ' ' not in line: f = line; continue
    tag, rest = line.split(' ', 1)
    for c in rest.split(' ; '):
        form, _, inp = c.partition(' || '); form = form.strip(); inp = inp.strip() or '-'
        if f[0] == 'D' and f in ('DCOUNTA','DGET','DPRODUCT','DSTDEV','DSTDEVP','DVAR','DVARP') and '(DB,' in form:
            form = re.sub(r'\b(DB|CA|CB|CN|CX)\b(?!\()', lambda m: AREA[m[1]], form); inp = DB
        inp = SPECIAL.get(inp, inp); form = form.replace('SHEET', 'Sheet1')
        if any(r[2:4] == (form, inp) for r in rows): continue
        n[f] += 1; slug = 'operator-power' if f == '^' else f.lower().replace('.', '-')
        rows.append((f'{slug}-{n[f]}', f, form, inp, tag))
import os
RE = {}; HERE = os.path.dirname(os.path.abspath(__file__)) + '/retag2.txt'
if os.path.exists(HERE):
    for l in open(HERE): a, b, t = l.rstrip('\n').split('\t'); RE[a, b] = t
rows = [r[:4] + (RE.get((r[2], r[3]), r[4]) if r[4] == '-' else r[4],) for r in rows]
tags = sorted({r[4] for r in rows} - {'-'})
left = [r[0] for r in rows if r[4] in ('N9-two-arguments',)]
HEAD = """# specs/0076 P5: the reference cases of the 24 functions of finance, databases,
# information and text, of the 15 whose powers and logarithms moved to the
# crate's own routines (P1), and of P4's limits (planning's rulings A to W).
# Every text and number is fictional, written for this file. The form is
# 0075.txt's: id, function, formula (no leading =; $1 to $9 name the case's
# input cells, @1 to @9 those of its second row, #a:b.h columns a to b, rows 1
# to h, of its block), inputs (- for none; a second row after ;, a block after
# ^), tag. The function is its stored name, or ^ for the operator; the two
# cases of VALUE that are arithmetic on a time text stand under VALUE.
# PRODUCT, STDEV, TRIMMEAN and VALUE hold a ruling's case and no more (ruling
# T 9). ctl-1 and ctl-2 are the controls of recalculation: they are written
# caching 999 and must come back 6.
#
# A tag that starts with a ruling's letter is a choice that ruling accepted (A
# to S of specs/0076), or a limit it states, or a fault it leaves (S2, W1).
# One is not a ruling's: K2-last-digit, where LibreOffice's digits 12 to 15
# differ, named as in 0075.txt. C- is a choice of the design notes, D- and X- a
# rule of Microsoft's page and an answer of Excel that part 4 asks with the
# choices beside them. Each has a case here for
# Excel to answer. J2-standard: ECMA-376 states the rule and Microsoft's page
# is silent. A tag LO- names a cause in LibreOffice: a rule Microsoft's page
# states, or an answer of Excel held in records/logs/m12p4-excel, that the
# saved probe shows it departs from.
# A number of more than 15 digits stands in a cell, not in the formula
# (specs/0075 ruling U 8).
"""
LOG0 = "# LOG(0): Excel's held answer is for LOG of an empty cell (log-3 of 0068.txt),\n# which is the same value (specs/0076 ruling T 2).\n"
SENT = "# Not sent: a call with an argument too many, which Excel is taken not to\n# accept in a formula; no source is held for that.\n"
with open(sys.argv[1], 'w') as w:
    w.write(HEAD + '# tags: ' + ' '.join(tags) + '\n' + SENT + '# not-sent: ' + ' '.join(left) + '\nctl-1\tcontrol\t$1*3\t2\t-\nctl-2\tcontrol\tSUM($1:$3)\t1|2|3\t-\n')
    w.write(''.join((LOG0 if r[2] == 'LOG(0)' else '') + '\t'.join(r) + '\n' for r in rows))
print(len(rows), 'cases', len(n), 'functions', len(tags), 'tags; fewer than five:', [k for k, v in n.items() if v < 5])
