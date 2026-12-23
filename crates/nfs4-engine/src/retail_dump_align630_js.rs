//! Round 630 Batch JS -- dump-numeric alignment of 12 functions (382..390 B, callers=2).
//!
//! All twelve code ranges are byte-identical in the seven ranges-mapped sparse dumps
//! (4635 B total).  Pins and the global observations below come from
//! `tools/research/dump_align_kit.py` (`kit.load()`, `kit.code_pin(ea, size)`).
//! Every model is pure and table-driven: it mirrors the branch order and arithmetic
//! read from the pinned disassembly (on disk its address constants are written in
//! the ledgers, while in the module the semantic strings name the called helpers).

#![allow(dead_code)]

pub const R630JS_DUMPS: [&str; 7] = [
    "pairfinal",
    "gstatecheck",
    "gstatecheck2",
    "inputlive",
    "inputlive2",
    "dialog",
    "pause",
];

#[derive(Clone, Copy, Debug)]
pub struct R630JsFn {
    pub name: &'static str,
    pub ea: u32,
    pub size: u16,
    pub sha256: &'static str,
    pub fnv64: u64,
    pub semantic: &'static str,
    pub test: &'static str,
}

pub const R630JS_FUNCS: [R630JsFn; 12] = [
    R630JsFn {
        name: "sub_414D80",
        ea: 0x0041_4D80,
        size: 382,
        sha256: "2112267e107b846ae3fe61bf95d7fc1882fb74a82a502a8f281d6a4c7e3e04d4",
        fnv64: 0x7771_B97D_B38E_C987,
        semantic: "roll=rand(100,0)%100; if dword_87EE74+3>=14 return that; else { if 413E80(a1)!=0 413DA0(a1,0); 413550(0,1,a1,42); 413A80(0,1,a1,36,dword[dword[a1+0x5b0]+0x1e8]); roll<=50 ? 4140E0(1,dword[a1+0x5b0],a1) : v9=41D060(),413F90(1,&v9,a1); 413330(0,1,*,a1); if dword_87EE74+3>=14||rand100<=50 -> 413DA0(a1,1) else {413EF0(1);413F20(a1); 4132E0(1)?413A80(0,0,a1,38,inner):413A80(0,0,a1,123,inner); if roll>50 413F90(0,&v9,a1)}; 413330(0,0,*,a1) }",
        test: "r630js_414d80_roll_branch",
    },
    R630JsFn {
        name: "sub_4F3E40",
        ea: 0x004F_3E40,
        size: 382,
        sha256: "385a08e90f1b52efc574cd9bbf66ecc16e4b30f069c1a07dfef89e14431af051",
        fnv64: 0x26EC_2356_BFA9_238A,
        semantic: "if byte[a1+7]==0: copy 20 dwords a1+0xf8; 439FE0(a1+8,&v8); v10=(v8[16]?byte[v8[17]+8]:1)&0x1f; if v8[16]==0||v10==0||v10==14||v8[19]!=0: if (dword[a1+0x1ac]&0x7fffffff)==0 { dword[a1+0x1ac]=(f32)(sub_547600(a1+0x14)*flt_59A48D); dword[a1+0x1c8]=0x30001; dword[a1+0x1a8]=0; copy 3 dwords a1+8->a1+0x1bc; a1[0x1b0..0x1b8]=-vec(a1+0x14,0x18,0x1c)*flt_59A48D*a1[0x20] }; copy 3 dwords a1+0xe4->a1+8; dword[a1+0x14]=dword[a1+0x1c]=0; if byte[a1+6]!=0 && (byte[a1+0x1f9]&2)!=0 tail 417260(a1)",
        test: "r630js_4f3e40_cancel_push",
    },
    R630JsFn {
        name: "sub_445560",
        ea: 0x0044_5560,
        size: 383,
        sha256: "c60788a0b3d89668b28ad4a09e20e76253d7f692db6b4f44e95c00b10b7f6a91",
        fnv64: 0x6391_C2EA_025A_6BCA,
        semantic: "for i<dword_7C4D44: obj=dword_661A88[i]; via [853B94]: 519300(6,obj+0x580),519300(21,0x448520); if byte[obj+0x1f8]&0xC via [853B90] 519300(25,obj+0x58c); via [853B94] 519300(30,obj+0x594),(30,obj+0x590),(40,obj+0x5a0),(50,obj+0x5a4); via [853B90] 519300(30,obj+0x598); if byte[obj+0x1f8]&0x20 via [853B90] 519300(100,0x44E380); via [853B90] 519300(100,0x44E620),(30,obj+0x59c); return i",
        test: "r630js_445560_channel_table",
    },
    R630JsFn {
        name: "sub_429FF0",
        ea: 0x0042_9FF0,
        size: 384,
        sha256: "451a070ce32bd8021f6eeb570b13b1c89e2181984e1f13d0fe945a8564257d69",
        fnv64: 0xC6C4_0FCB_4EA5_5D1D,
        semantic: "if dword_7C4BEC==1: a1==1 -> rand100<=50?33:32; else 52B0C0()==a1 -> rand100<=50?a1+32:41; else a1+32. if 52B0C0()==2 -> a1==1?18:28. v14= a1<2?(a1==1?rand3+16:a1+19):(a1==2?(rand&1)+19:a1==3?(rand&1)+21:a1+19); if 52B0C0()!=a1 return v14; if rand100>50 && dword_7C4BEC<1 return 28; return a1<2?a1+19:a1<=2?19:a1==3?21:a1+19",
        test: "r630js_429ff0_pool_decisions",
    },
    R630JsFn {
        name: "sub_482B70",
        ea: 0x0048_2B70,
        size: 384,
        sha256: "f959bc5fcef24444fbc69b0827987d99a263962559c749bf206a7bf4c7726a33",
        fnv64: 0x4676_BF2D_EEB0_2942,
        semantic: "ax: <0xD ->0; 0xD -> if 0<=dword_5B761C<dword_726E50 and ptr=dword[dword_726E58+4*i]!=0 *ptr=1; return 1; 0x1B ->3; 0x4800 -> --dword_5B761C, if <0 =dword_726E50-1, 4826F0(cursor), 0; 0x4B00 -> --dword_5B7614, if <0 =dword_726CF0-1, 4817A0(cursor), 0; 0x4D00 -> ++dword_5B7614, if >dword_726CF0-1 =0, 4817A0(cursor), 0; 0x5000 -> ++dword_5B761C, if >dword_726E50-1 =0, 4826F0(cursor), 0; else 0",
        test: "r630js_482b70_switch_cursor",
    },
    R630JsFn {
        name: "sub_489F40",
        ea: 0x0048_9F40,
        size: 387,
        sha256: "7d057dc9f967eb04bfebb6112fa732a8396ab89f93c74b14288be85a70e44cde",
        fnv64: 0x584C_4B40_9A2A_90F9,
        semantic: "a1=eax,a2=edx,a3=ecx,a4=ebx; v21=a4; v20=dword[a1+4]; for idx=0 while v20: if v20[1]!=0 copy NUL-terminated string to stack; color=[ebp+0x18]; if [ebp+0x10]!=0 || [ebp+0x14]==idx color=[ebp+0x1c]; if (byte[v20+8]&2)&&(dword_9E6D54&8)==0 color=-1 else color|=0xFF000000; 49F400(buf,dword[a2+0x10]-2,0x12,0x12); mode=byte[a2+0xc]&1?0:(byte[a2+0xc]&4?2:1); 49F990(mode,color, x=v21+(mode==2?width/2:mode==1?width:0), 0x12, a3); v21+=dword[a2+0x10]+1; v20=*v20; a2=*a2; idx++; return idx?idx-1:0",
        test: "r630js_489f40_text_rows",
    },
    R630JsFn {
        name: "sub_4EEA10",
        ea: 0x004E_EA10,
        size: 388,
        sha256: "18695e0786c4df97a086103f24ee690a3ff055c78592b99bb37c6896839c56a1",
        fnv64: 0xB305_60CC_FCF2_5CD2,
        semantic: "a4=ebx: if non-null local palette={a4[0],a4[4],a4[8],a4[12]}, sel=4EF310(a3,a4), ptr13=base+0x8e4+4*sel, ptr12=base+0x8a4+4*sel, ptr11=base+0x864+4*sel, ptr10=&palette; for i=0..255 (pixel=p, alpha=byte[p+3]): alpha<0x40 -> ptr13, else alpha<0x80 -> ptr12, else alpha<0xC4 -> ptr11, else alpha!=0xFF -> ptr10; 4EE950(p,src,i); return 255 (a4==0 leaves the locals uninitialised, not modeled)",
        test: "r630js_4eea10_alpha_chain",
    },
    R630JsFn {
        name: "sub_564869",
        ea: 0x0056_4869,
        size: 388,
        sha256: "2639c811e3f5c9225b73da1222369676dd0c05e50a2b0fef6b4f8975f35bcb82",
        fnv64: 0x9111_1DFB_0CDC_21B5,
        semantic: "memcpy(dst=eax, src=edx, n=ebx): if dst&7 !=0 pre-align 1/2/4 while (dst&1/2/4) and n>=size; then copy 128 B blocks while n>=128, 32 B blocks, 8 B blocks, remaining v24=n mod 8: copy 4 if >=4, 2 if >=2, 1 if !=0; advance src/dst; return dst+n",
        test: "r630js_564869_memcpy_blocks",
    },
    R630JsFn {
        name: "sub_5061F0",
        ea: 0x0050_61F0,
        size: 389,
        sha256: "6a185fcf46fe3487413a09100f23c8fbf2664197eda813dc9cde5ed156918c9e",
        fnv64: 0xF7C9_6A85_D6EF_2E0A,
        semantic: "eax=a1,edx=a2,ebx=a3; word_5BE930=(4AA4C0(0x82)-0xb5); if 4AA050()!=0: ebx=((dword[a1+0x62]>>16)+(dword[a1+0xa]>>16))-(sign16(word_5BE930)+0x152), ecx=0x10, eax=edx=0x82, push 0xFF0851C5, eax=4AA4C0()+0x8c, 537910; if word[a1+0x68]!=0||word[dword[a1+0x7c]]!=0||dword_8288C0!=0: 537910(ecx=dword[a1+0x64]>>16,ebx=dword[a1+0x62]>>16,edx=dword[a1+0xc]>>16,eax=dword[a1+0xa]>>16,push 0xE00F0532); label = (4EC990(a1+0x6e)!=0 && 490430()==0 && (byte_8287C0&1)==0) ? 0x59E08E : 0x59E093; if 4AA050()!=0: ecx=(a3<<24)+0xffffff,ebx=dword[a1+0x6c]>>16,edx=dword[a1+0x6e]>>16 else ecx=(4AA380(dword_5B926C>>16)<<24)+0xffffff,ebx=dword_5B926C>>16,edx=(dword_5B9256>>16)+0x8c; 534620(label); 536110(sign_extend((i16)eax)); return a2",
        test: "r630js_5061f0_paint_labels",
    },
    R630JsFn {
        name: "sub_55FCA0",
        ea: 0x0055_FCA0,
        size: 389,
        sha256: "534bdabca37b1cf61715cf96e70315edccb2dbd5f382d31e6f424be2d5385d1b",
        fnv64: 0x4680_79D7_3293_EF9B,
        semantic: "a1=eax, v1=2*dword_9EECBC, color=byte_9EECA4; if a1!=0: 9EED08=9EECB4,9EED10=9EECB8-1,9EED0C=0,9EED14=9EEC94; forward scan i=9EED08..9EED10 with acc=9EECD8, step=9EED14, ptr=9EECC0, out=9EECD4: while acc>=*ptr skip slot (advance ptr/out/acc/step); else commit state if i>old9EED08, mark 1, fill *ptr++=acc, out[0]=color while acc<*ptr; then v15=9EED0C, i=9EED08-1, ptr=9EECC0-4, step=9EED14-v1, acc=9EECD8-step, out=9EECD4-1; if mark==0 scan backward while i>=v15: if acc<*ptr commit state, mark=1, break; else i--,ptr-=4,out--,step-=v1,acc-=step; backward fill while i>=v15 && acc<*ptr: i--,out--,step-=v1,*ptr=acc,ptr--,acc-=step,out[1]=color; return mark",
        test: "r630js_55fca0_scan_state",
    },
    R630JsFn {
        name: "sub_5752E0",
        ea: 0x0057_52E0,
        size: 389,
        sha256: "07bb4c2e60ae20c36c7f9f92731df56153a016d4064ef1fcbba2d34f75897957",
        fnv64: 0x7DF0_BA49_EC2D_4F73,
        semantic: "eax=a1; if dword_5C78A0==0 dword_5C78A0=dword_5C397C/4; if dword_5C39FC!=0 return 0; gate-wait(3*dword_5C397C/2) then 575F00(a1,3,0x5AAEE4=\"+++\"); gate-wait; 575F00(a1,5,dword_5C78A4=\"ATE1\\r\"); gate-wait(dword_5C78A0); 575B40(a1); if 5751A0(0x5AAEE8=\"AT\",0)==0 return 0; return 574EE0(a1,2*dword_5C397C)==0; each wait: 5467E0(0)?54A830(n):546790(n) and any failure sets dword_5C39FC=1 and returns 0",
        test: "r630js_5752e0_ate_stream",
    },
    R630JsFn {
        name: "sub_46D4A0",
        ea: 0x0046_D4A0,
        size: 390,
        sha256: "42f33a8e7a08563b69a0ae8169baef0683857045443e3ef6c5987ce2f5660c67",
        fnv64: 0x0A53_5B70_3DDF_CC64,
        semantic: "if dword_68943C==0 { 46D2F0(); if still 0 return 0 }; if dword_689440==0 { swap=SwapMouseButton(1); dword_689520=swap; if !swap SwapMouseButton(0); if (*dword_68943C)->vtbl[3](obj,&5C95B0,&dword_689440,0) return 0; if (*dword_689440)->vtbl[11](dev,dword_589A00) return 0; if 46EF20(eax=0x11,edx=5)==0 return 0; h=CreateEventA(0,0,0,0); dword_689524=h; if h==0 return 0; if (*dword_689440)->vtbl[12](dev,h) return 0; if (*dword_689440)->vtbl[6](dev,1,{0x14,0x10,0,0,0x20}) return 0; dword_689528=54DAC0(0x20); 54DB30(0x20,0x46F240) }; if dword_689440!=0 46F020(0x11); dword_689518=dword_68951C=0; 46D6E0(ebx=0x280,ecx=0x1E0,eax=0,edx=0); return 1",
        test: "r630js_46d4a0_init_fastpath",
    },
];

pub const R630JS_TOTAL_BYTES: u32 = 4635;
pub const R630JS_PIN_DUMPS_AGREE: u8 = 7;

// ---------------------------------------------------------------------------
// Dump observations (kit.load() reads; array order = R630JS_DUMPS)
// ---------------------------------------------------------------------------

pub struct R630JsU32Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u32; 7],
}

pub const R630JS_U32_OBS: &[R630JsU32Obs] = &[
    R630JsU32Obs {
        label: "414D80.87EE74",
        ea: 0x0087EE74,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "445560.7C4D44",
        ea: 0x007C4D44,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R630JsU32Obs {
        label: "445560.853B94",
        ea: 0x00853B94,
        vals: [
            0x05C30878, 0x032A0878, 0x03350878, 0x032C0878, 0x032A0878, 0, 0x03220878,
        ],
    },
    R630JsU32Obs {
        label: "445560.853B90",
        ea: 0x00853B90,
        vals: [
            0x05C33A80, 0x032A3A80, 0x03353A80, 0x032C3A80, 0x032A3A80, 0, 0x03223A80,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_0",
        ea: 0x00661A88,
        vals: [
            0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0x00661D98, 0, 0x00661D98,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_1",
        ea: 0x00661A8C,
        vals: [
            0x0066286C, 0x0066286C, 0x0066286C, 0x0066286C, 0x0066286C, 0, 0x0066286C,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_2",
        ea: 0x00661A90,
        vals: [
            0x00663340, 0x00663340, 0x00663340, 0x00663340, 0x00663340, 0, 0x00663340,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_3",
        ea: 0x00661A94,
        vals: [
            0x00663E14, 0x00663E14, 0x00663E14, 0x00663E14, 0x00663E14, 0, 0x00663E14,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_4",
        ea: 0x00661A98,
        vals: [
            0x006648E8, 0x006648E8, 0x006648E8, 0x006648E8, 0x006648E8, 0, 0x006648E8,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_5",
        ea: 0x00661A9C,
        vals: [
            0x006653BC, 0x006653BC, 0x006653BC, 0x006653BC, 0x006653BC, 0, 0x006653BC,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_6",
        ea: 0x00661AA0,
        vals: [
            0x00665E90, 0x00665E90, 0x00665E90, 0x00665E90, 0x00665E90, 0, 0x00665E90,
        ],
    },
    R630JsU32Obs {
        label: "445560.661A88_7",
        ea: 0x00661AA4,
        vals: [
            0x00666964, 0x00666964, 0x00666964, 0x00666964, 0x00666964, 0, 0x00666964,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_1F8",
        ea: 0x00661F90,
        vals: [5, 5, 5, 5, 5, 0, 5],
    },
    R630JsU32Obs {
        label: "445560.obj0_580",
        ea: 0x00662318,
        vals: [
            0x004F4310, 0x004F4310, 0x004F4310, 0x004F4310, 0x004F4310, 0, 0x004F4310,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_58C",
        ea: 0x00662324,
        vals: [
            0x0052B400, 0x0052B400, 0x0052B400, 0x0052B400, 0x0052B400, 0, 0x0052B400,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_590",
        ea: 0x00662328,
        vals: [
            0x00502370, 0x00502370, 0x00502370, 0x00502370, 0x00502370, 0, 0x00502370,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_594",
        ea: 0x0066232C,
        vals: [
            0x004F64E0, 0x004F64E0, 0x004F64E0, 0x004F64E0, 0x004F64E0, 0, 0x004F64E0,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_598",
        ea: 0x00662330,
        vals: [
            0x004F6850, 0x004F6850, 0x004F6850, 0x004F6850, 0x004F6850, 0, 0x004F6850,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_59C",
        ea: 0x00662334,
        vals: [
            0x004F7020, 0x004F7020, 0x004F7020, 0x004F7020, 0x004F7020, 0, 0x004F7020,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_5A0",
        ea: 0x00662338,
        vals: [
            0x0045E2B0, 0x0045E2B0, 0x0045E2B0, 0x0045E2B0, 0x0045E2B0, 0, 0x0045E2B0,
        ],
    },
    R630JsU32Obs {
        label: "445560.obj0_5A4",
        ea: 0x0066233C,
        vals: [
            0x0044DDD0, 0x0044DDD0, 0x0044DDD0, 0x0044DDD0, 0x0044DDD0, 0, 0x0044DDD0,
        ],
    },
    R630JsU32Obs {
        label: "4F3E40.59A48D_f32",
        ea: 0x0059A48D,
        vals: [
            0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000, 0x3F000000,
        ],
    },
    R630JsU32Obs {
        label: "429FF0.7C4BEC",
        ea: 0x007C4BEC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "482B70.726E50",
        ea: 0x00726E50,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "482B70.726E58",
        ea: 0x00726E58,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "482B70.5B761C",
        ea: 0x005B761C,
        vals: [
            0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF,
        ],
    },
    R630JsU32Obs {
        label: "482B70.5B7614",
        ea: 0x005B7614,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "482B70.726CF0",
        ea: 0x00726CF0,
        vals: [5, 5, 5, 5, 5, 5, 5],
    },
    R630JsU32Obs {
        label: "489F40.9E6D54",
        ea: 0x009E6D54,
        vals: [
            0x00000FE2, 0x00000F78, 0x00000F7A, 0x000011AF, 0x000011AF, 0x00000918, 0x00001650,
        ],
    },
    R630JsU32Obs {
        label: "5061F0.8288C0",
        ea: 0x008288C0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "5061F0.5B926C",
        ea: 0x005B926C,
        vals: [
            0x005A0006, 0x005A0006, 0x005A0006, 0x005A0006, 0x005A0006, 0x014F0076, 0x005A0006,
        ],
    },
    R630JsU32Obs {
        label: "5061F0.5B9256",
        ea: 0x005B9256,
        vals: [
            0x00060000, 0x00060000, 0x00060000, 0x00060000, 0x00060000, 0x00130000, 0x00060000,
        ],
    },
    R630JsU32Obs {
        label: "5061F0.5BE92E",
        ea: 0x005BE92E,
        vals: [
            0xFF510000, 0xFF510000, 0xFF510000, 0xFF510000, 0xFF510000, 0xFF510000, 0xFF510000,
        ],
    },
    R630JsU32Obs {
        label: "55FCA0.9EECBC",
        ea: 0x009EECBC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EED08",
        ea: 0x009EED08,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EED10",
        ea: 0x009EED10,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EED0C",
        ea: 0x009EED0C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EED14",
        ea: 0x009EED14,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EECD8",
        ea: 0x009EECD8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EECC0",
        ea: 0x009EECC0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EECD4",
        ea: 0x009EECD4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EECB4",
        ea: 0x009EECB4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EECB8",
        ea: 0x009EECB8,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "55FCA0.9EEC94",
        ea: 0x009EEC94,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "5752E0.5C78A0",
        ea: 0x005C78A0,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "5752E0.5C39FC",
        ea: 0x005C39FC,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "5752E0.5C397C",
        ea: 0x005C397C,
        vals: [
            0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080, 0x00000080,
        ],
    },
    R630JsU32Obs {
        label: "5752E0.5C78A4",
        ea: 0x005C78A4,
        vals: [
            0x005AACB0, 0x005AACB0, 0x005AACB0, 0x005AACB0, 0x005AACB0, 0x005AACB0, 0x005AACB0,
        ],
    },
    R630JsU32Obs {
        label: "46D4A0.68943C",
        ea: 0x0068943C,
        vals: [
            0x0DD6986C, 0x180DDC8C, 0x180EECFC, 0x180E260C, 0x180C7BEC, 0x180FA934, 0x17F0C38C,
        ],
    },
    R630JsU32Obs {
        label: "46D4A0.689440",
        ea: 0x00689440,
        vals: [
            0x0DD8A6BC, 0x181B4834, 0x1819BADC, 0x181A9154, 0x1818EE74, 0x181AA0F4, 0x17FB53D4,
        ],
    },
    R630JsU32Obs {
        label: "46D4A0.689520",
        ea: 0x00689520,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "46D4A0.689524",
        ea: 0x00689524,
        vals: [
            0x00000BB4, 0x00000B18, 0x00000B18, 0x00000B18, 0x00000B18, 0x00000AE0, 0x00000AE8,
        ],
    },
    R630JsU32Obs {
        label: "46D4A0.689528",
        ea: 0x00689528,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "46D4A0.689518",
        ea: 0x00689518,
        vals: [0, 0, 0, 0, 0, 1, 0],
    },
    R630JsU32Obs {
        label: "46D4A0.68951C",
        ea: 0x0068951C,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
    R630JsU32Obs {
        label: "46D4A0.58F4C8",
        ea: 0x0058F4C8,
        vals: [
            0x761A31A0, 0x761A31A0, 0x761A31A0, 0x761A31A0, 0x761A31A0, 0x767331A0, 0x767331A0,
        ],
    },
    R630JsU32Obs {
        label: "46D4A0.58F804",
        ea: 0x0058F804,
        vals: [
            0x76481AD0, 0x76481AD0, 0x76481AD0, 0x76481AD0, 0x76481AD0, 0x776C1AD0, 0x776C1AD0,
        ],
    },
    R630JsU32Obs {
        label: "46D4A0.589A00",
        ea: 0x00589A00,
        vals: [
            0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000018, 0x00000018,
        ],
    },
];

pub struct R630JsU16Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u16; 7],
}

pub const R630JS_U16_OBS: &[R630JsU16Obs] = &[R630JsU16Obs {
    label: "5061F0.5BE930",
    ea: 0x005BE930,
    vals: [0xFF51, 0xFF51, 0xFF51, 0xFF51, 0xFF51, 0xFF51, 0xFF51],
}];

pub struct R630JsU8Obs {
    pub label: &'static str,
    pub ea: u32,
    pub vals: [u8; 7],
}

pub const R630JS_U8_OBS: &[R630JsU8Obs] = &[
    R630JsU8Obs {
        label: "5061F0.8287C0",
        ea: 0x008287C0,
        vals: [8, 8, 8, 8, 8, 8, 8],
    },
    R630JsU8Obs {
        label: "55FCA0.9EECA4",
        ea: 0x009EECA4,
        vals: [0, 0, 0, 0, 0, 0, 0],
    },
];

pub struct R630JsStrObs {
    pub label: &'static str,
    pub ea: u32,
    pub bytes: &'static [u8],
}

pub const R630JS_STR_OBS: &[R630JsStrObs] = &[
    R630JsStrObs {
        label: "5061F0.59E08E",
        ea: 0x0059E08E,
        bytes: b"\x62\x75\x74\x35",
    },
    R630JsStrObs {
        label: "5061F0.59E093",
        ea: 0x0059E093,
        bytes: b"\x62\x75\x74\x34",
    },
    R630JsStrObs {
        label: "5752E0.5AACB0",
        ea: 0x005AACB0,
        bytes: b"\x41\x54\x45\x31\x0d",
    },
    R630JsStrObs {
        label: "5752E0.5AAEE4",
        ea: 0x005AAEE4,
        bytes: b"\x2b\x2b\x2b",
    },
    R630JsStrObs {
        label: "5752E0.5AAEE8",
        ea: 0x005AAEE8,
        bytes: b"\x41\x54",
    },
];

// ---------------------------------------------------------------------------
// Per-function literals (all taken from the pinned byte ranges)
// ---------------------------------------------------------------------------

// sub_414D80
pub const R630JS_414D80_RAND_MOD: u32 = 100;
pub const R630JS_414D80_ROLL_MAX: u32 = 0x32; // 50
pub const R630JS_414D80_LIMIT: u32 = 0xE; // 14
pub const R630JS_414D80_BIAS: u32 = 3;
pub const R630JS_414D80_TAG_42: u32 = 42;
pub const R630JS_414D80_TAG_36: u32 = 36;
pub const R630JS_414D80_TAG_38: u32 = 38;
pub const R630JS_414D80_TAG_123: u32 = 123;
pub const R630JS_414D80_OBJ_STRIDE: u32 = 0x5B0;
pub const R630JS_414D80_OBJ_INNER: u32 = 0x1E8;

// sub_4F3E40
pub const R630JS_4F3E40_V8_DWORDS: usize = 20;
pub const R630JS_4F3E40_V8_SRC: u32 = 0xF8;
pub const R630JS_4F3E40_CLASS_MASK: u8 = 0x1F;
pub const R630JS_4F3E40_CLASS_SPECIAL: u8 = 0x0E;
pub const R630JS_4F3E40_SCALE_BITS: u32 = 0x3F00_0000; // 0.5
pub const R630JS_4F3E40_MAGIC_1C8: u32 = 0x0003_0001;
pub const R630JS_4F3E40_TAIL_BIT: u8 = 2;
pub const R630JS_4F3E40_LAST_BYTES: u32 = 0x1F9;

// sub_445560
pub const R630JS_445560_CH_A: u32 = 0x0085_3B94;
pub const R630JS_445560_CH_B: u32 = 0x0085_3B90;
pub const R630JS_445560_FLAG_BYTE: u32 = 0x1F8;
pub const R630JS_445560_FLAG_25: u8 = 0x0C;
pub const R630JS_445560_FLAG_100: u8 = 0x20;
pub const R630JS_445560_CB_448520: u32 = 0x0044_8520;
pub const R630JS_445560_CB_44E380: u32 = 0x0044_E380;
pub const R630JS_445560_CB_44E620: u32 = 0x0044_E620;
pub const R630JS_445560_OFFSETS: [u32; 9] = [
    0x580, 0x58C, 0x590, 0x594, 0x598, 0x59C, 0x5A0, 0x5A4, 0x1F8,
];

// sub_429FF0
pub const R630JS_429FF0_RET_A: u32 = 0x21; // 33
pub const R630JS_429FF0_RET_B: u32 = 0x20; // 32
pub const R630JS_429FF0_RET_41: u32 = 0x29;
pub const R630JS_429FF0_RET_18: u32 = 0x12;
pub const R630JS_429FF0_RET_28: u32 = 0x1C;
pub const R630JS_429FF0_ADD_32: u32 = 0x20;
pub const R630JS_429FF0_ADD_19: u32 = 0x13;
pub const R630JS_429FF0_ADD_16: u32 = 0x10;
pub const R630JS_429FF0_ADD_21: u32 = 0x15;

// sub_482B70
pub const R630JS_482B70_PREV_SCENE: u16 = 0x4800;
pub const R630JS_482B70_PREV_TRACK: u16 = 0x4B00;
pub const R630JS_482B70_NEXT_TRACK: u16 = 0x4D00;
pub const R630JS_482B70_NEXT_SCENE: u16 = 0x5000;
pub const R630JS_482B70_TICK: u16 = 0x0D;
pub const R630JS_482B70_TICK_RET: i32 = 1;
pub const R630JS_482B70_TAG_RET: i32 = 3;

// sub_489F40
pub const R630JS_489F40_COLOR_ALPHA: u32 = 0xFF;
pub const R630JS_489F40_GLOBAL_HIDE_BIT: u32 = 8;
pub const R630JS_489F40_NODE_HIDE_BIT: u8 = 2;
pub const R630JS_489F40_MODE0_BIT: u8 = 1;
pub const R630JS_489F40_MODE2_BIT: u8 = 4;
pub const R630JS_489F40_CALL_ECX: u32 = 0x12;

// sub_4EEA10
pub const R630JS_4EEA10_BASE11: u32 = 0x864;
pub const R630JS_4EEA10_BASE12: u32 = 0x8A4;
pub const R630JS_4EEA10_BASE13: u32 = 0x8E4;
pub const R630JS_4EEA10_ALPHA_40: u8 = 0x40;
pub const R630JS_4EEA10_ALPHA_80: u8 = 0x80;
pub const R630JS_4EEA10_ALPHA_C4: u8 = 0xC4;
pub const R630JS_4EEA10_IN_RET: u8 = 255;

// sub_564869
pub const R630JS_564869_BLOCK_128: i32 = 128;
pub const R630JS_564869_BLOCK_32: i32 = 32;
pub const R630JS_564869_BLOCK_8: i32 = 8;

// sub_5061F0
pub const R630JS_5061F0_PRINTF_ARG: u32 = 0x82; // 130
pub const R630JS_5061F0_PRINTF_SUB: u32 = 0xB5; // 181
pub const R630JS_5061F0_WORD_EA: u32 = 0x5BE930;
pub const R630JS_5061F0_PUSH_1: u32 = 0xFF08_51C5;
pub const R630JS_5061F0_PUSH_2: u32 = 0xE00F_0532;
pub const R630JS_5061F0_LABEL_A: u32 = 0x0059_E08E;
pub const R630JS_5061F0_LABEL_B: u32 = 0x0059_E093;
pub const R630JS_5061F0_DEPTH_BIAS: u32 = 0x152;
pub const R630JS_5061F0_COLOR_ADD: u32 = 0x8C;
pub const R630JS_5061F0_EDX_ARG: u32 = 0x82;
pub const R630JS_5061F0_ECX_ARG: u32 = 0x10;

// sub_55FCA0
pub const R630JS_55FCA0_COLOR_EA: u32 = 0x009E_ECA4;
pub const R630JS_55FCA0_STRIDE_EA: u32 = 0x009E_ECBC;

// sub_5752E0
pub const R630JS_5752E0_PLUS_STR_EA: u32 = 0x005A_AEE4;
pub const R630JS_5752E0_ATE_STR_EA: u32 = 0x005A_ACB0;
pub const R630JS_5752E0_AT_STR_EA: u32 = 0x005A_AEE8;
pub const R630JS_5752E0_PLUS_LEN: u32 = 3;
pub const R630JS_5752E0_ATE_LEN: u32 = 5;
pub const R630JS_5752E0_DIV4: u32 = 4;

// sub_46D4A0
pub const R630JS_46D4A0_DI_VERSION: u32 = 0x11; // 17
pub const R630JS_46D4A0_DI_VERB: u32 = 5;
pub const R630JS_46D4A0_BIFF: (u32, u32, u32, u32, u32) = (0x14, 0x10, 0, 0, 0x20);
pub const R630JS_46D4A0_EVENT_W: u32 = 0x280; // 640
pub const R630JS_46D4A0_EVENT_H: u32 = 0x1E0; // 480
pub const R630JS_46D4A0_ATOM_LEN: u32 = 0x20;
pub const R630JS_46D4A0_VTBL_CREATE: u32 = 0x0C;
pub const R630JS_46D4A0_VTBL_SET_FMT: u32 = 0x2C;
pub const R630JS_46D4A0_VTBL_SET_EVENT: u32 = 0x30;
pub const R630JS_46D4A0_VTBL_COOP: u32 = 0x18;

// ---------------------------------------------------------------------------
// Pure models
// ---------------------------------------------------------------------------

fn _r630js_le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// --- sub_414D80 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js414Branch {
    Roll50,
    RollGt50,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R630Js414Out {
    /// Value returned immediately when dword_87EE74 + 3 >= 14.
    early: Option<i32>,
    branch: Option<R630Js414Branch>,
    events: Vec<&'static str>,
}

fn r630js_414d80_model(
    g87ee74: u32,
    roll1: u32,
    roll2: u32,
    has_413e80: bool,
    has_4132e0: bool,
) -> R630Js414Out {
    let e = g87ee74.wrapping_add(R630JS_414D80_BIAS);
    if (e as i32) >= R630JS_414D80_LIMIT as i32 {
        return R630Js414Out {
            early: Some(e as i32),
            branch: None,
            events: Vec::new(),
        };
    }
    let mut ev = Vec::new();
    ev.push("413e80");
    if has_413e80 {
        ev.push("413da0(0)");
    }
    ev.push("413550(42)");
    ev.push("413a80(36)");
    let branch = if roll1 <= R630JS_414D80_ROLL_MAX {
        ev.push("4140e0");
        R630Js414Branch::Roll50
    } else {
        ev.push("41d060");
        ev.push("413f90(1)");
        R630Js414Branch::RollGt50
    };
    ev.push("413330(1)");
    let e2 = g87ee74.wrapping_add(R630JS_414D80_BIAS);
    if (e2 as i32) >= R630JS_414D80_LIMIT as i32 || roll2 <= R630JS_414D80_ROLL_MAX {
        ev.push("413da0(1)");
    } else {
        ev.push("413ef0");
        ev.push("413f20");
        ev.push(if has_4132e0 {
            "413a80(38)"
        } else {
            "413a80(123)"
        });
        if roll1 > R630JS_414D80_ROLL_MAX {
            ev.push("413f90(0)");
        }
    }
    ev.push("413330(0)");
    R630Js414Out {
        early: None,
        branch: Some(branch),
        events: ev,
    }
}

// --- sub_4F3E40 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R630Js4FState {
    b6: u8,
    b7: u8,
    b1f9: u8,
    pos: [u32; 3],
    f14: u32,
    f18: u32,
    f1c: u32,
    f20: u32,
    saved: [u32; 3],
    f1a8: u32,
    f1ac: u32,
    f1b0: u32,
    f1b4: u32,
    f1b8: u32,
    f1bc: [u32; 3],
    f1c8: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js4FPath {
    Early7,
    NoData,
    Canonical,
    Tail417260,
}

fn r630js_4f3e40_model(
    st: &mut R630Js4FState,
    v8_16: u32,
    v8_17_class: Option<u8>,
    v8_19: u32,
    v2: f64,
) -> R630Js4FPath {
    if st.b7 != 0 {
        return R630Js4FPath::Early7;
    }
    let v10 = if v8_16 == 0 {
        1u8
    } else {
        v8_17_class.expect("v8[17] null would fault in retail") & R630JS_4F3E40_CLASS_MASK
    };
    if !(v8_16 == 0 || v10 == 0 || v10 == R630JS_4F3E40_CLASS_SPECIAL || v8_19 != 0) {
        return R630Js4FPath::NoData;
    }
    if st.f1ac & 0x7FFF_FFFF == 0 {
        let scale = f32::from_bits(R630JS_4F3E40_SCALE_BITS);
        st.f1ac = ((v2 * scale as f64) as f32).to_bits();
        st.f1c8 = R630JS_4F3E40_MAGIC_1C8;
        st.f1a8 = 0;
        st.f1bc = st.pos;
        let f20 = f32::from_bits(st.f20);
        st.f1b0 = ((-f32::from_bits(st.f14)) * scale * f20).to_bits();
        st.f1b4 = ((-f32::from_bits(st.f18)) * scale * f20).to_bits();
        st.f1b8 = ((-f32::from_bits(st.f1c)) * scale * f20).to_bits();
    }
    st.pos = st.saved;
    st.f14 = 0;
    st.f1c = 0;
    if st.b6 != 0 && (st.b1f9 & R630JS_4F3E40_TAIL_BIT) != 0 {
        return R630Js4FPath::Tail417260;
    }
    R630Js4FPath::Canonical
}

// --- sub_445560 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R630Js445Obj {
    f1f8: u8,
    f580: u32,
    f58c: u32,
    f590: u32,
    f594: u32,
    f598: u32,
    f59c: u32,
    f5a0: u32,
    f5a4: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js445Ch {
    A,
    B,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R630Js445Call {
    ch: R630Js445Ch,
    kind: u32,
    arg: u32,
}

fn r630js_445560_model(count: u32, roster: &[R630Js445Obj]) -> (u32, Vec<R630Js445Call>) {
    let mut calls = Vec::new();
    let mut i = 0u32;
    while i < count {
        let o = roster[i as usize];
        calls.push(R630Js445Call {
            ch: R630Js445Ch::A,
            kind: 6,
            arg: o.f580,
        });
        calls.push(R630Js445Call {
            ch: R630Js445Ch::A,
            kind: 21,
            arg: R630JS_445560_CB_448520,
        });
        if o.f1f8 & R630JS_445560_FLAG_25 != 0 {
            calls.push(R630Js445Call {
                ch: R630Js445Ch::B,
                kind: 25,
                arg: o.f58c,
            });
        }
        calls.push(R630Js445Call {
            ch: R630Js445Ch::A,
            kind: 30,
            arg: o.f594,
        });
        calls.push(R630Js445Call {
            ch: R630Js445Ch::A,
            kind: 30,
            arg: o.f590,
        });
        calls.push(R630Js445Call {
            ch: R630Js445Ch::A,
            kind: 40,
            arg: o.f5a0,
        });
        calls.push(R630Js445Call {
            ch: R630Js445Ch::A,
            kind: 50,
            arg: o.f5a4,
        });
        calls.push(R630Js445Call {
            ch: R630Js445Ch::B,
            kind: 30,
            arg: o.f598,
        });
        if o.f1f8 & R630JS_445560_FLAG_100 != 0 {
            calls.push(R630Js445Call {
                ch: R630Js445Ch::B,
                kind: 100,
                arg: R630JS_445560_CB_44E380,
            });
        }
        calls.push(R630Js445Call {
            ch: R630Js445Ch::B,
            kind: 100,
            arg: R630JS_445560_CB_44E620,
        });
        calls.push(R630Js445Call {
            ch: R630Js445Ch::B,
            kind: 30,
            arg: o.f59c,
        });
        i += 1;
    }
    (i, calls)
}

// --- sub_429FF0 -----------------------------------------------------------------

fn r630js_429ff0_model<S: FnMut() -> u32, R: FnMut(u32) -> u32>(
    a1: u32,
    g7c4bec: u32,
    s52b0c0: &mut S,
    rng: &mut R,
) -> u32 {
    if g7c4bec == 1 {
        if a1 == 1 {
            return if rng(100) <= 0x32 { 0x21 } else { 0x20 };
        }
        if s52b0c0() == a1 {
            return if rng(100) <= 0x32 { a1 + 0x20 } else { 0x29 };
        }
        return a1 + 0x20;
    }
    if s52b0c0() == 2 {
        return if a1 == 1 { 0x12 } else { 0x1C };
    }
    let v14 = if a1 < 2 {
        if a1 == 1 {
            rng(3) % 3 + 0x10
        } else {
            a1 + 0x13
        }
    } else if a1 <= 2 {
        (rng(1) & 1) + 0x13
    } else if a1 == 3 {
        (rng(1) & 1) + 0x15
    } else {
        a1 + 0x13
    };
    if s52b0c0() != a1 {
        return v14;
    }
    if rng(100) > 0x32 && g7c4bec < 1 {
        return 0x1C;
    }
    if a1 < 2 {
        a1 + 0x13
    } else if a1 <= 2 {
        0x13
    } else if a1 == 3 {
        0x15
    } else {
        a1 + 0x13
    }
}

// --- sub_482B70 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R630Js482State {
    scene_count: i32,
    scene_cursor: i32,
    track_count: i32,
    track_cursor: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js482Call {
    Scene(i32),
    Track(i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R630Js482Out {
    ret: i32,
    set_slot: Option<usize>,
    call: Option<R630Js482Call>,
}

fn r630js_482b70_model(a1: u16, st: &mut R630Js482State, scene_ptrs: &[u32]) -> R630Js482Out {
    let mut out = R630Js482Out {
        ret: 0,
        set_slot: None,
        call: None,
    };
    if a1 < 0x4800 {
        if a1 < 0x0D {
            return out;
        }
        if a1 > 0x0D {
            out.ret = if a1 == 0x1B { 3 } else { 0 };
            return out;
        }
        if st.scene_cursor >= 0 && st.scene_cursor < st.scene_count {
            let idx = st.scene_cursor as usize;
            if scene_ptrs.get(idx).copied().unwrap_or(0) != 0 {
                out.set_slot = Some(idx);
            }
        }
        out.ret = 1;
        return out;
    }
    let scene_last = st.scene_count.wrapping_sub(1);
    let track_last = st.track_count.wrapping_sub(1);
    match a1 {
        0x4800 => {
            st.scene_cursor = st.scene_cursor.wrapping_sub(1);
            if st.scene_cursor < 0 {
                st.scene_cursor = scene_last;
            }
            out.call = Some(R630Js482Call::Scene(st.scene_cursor));
        }
        0x4B00 => {
            st.track_cursor = st.track_cursor.wrapping_sub(1);
            if st.track_cursor < 0 {
                st.track_cursor = track_last;
            }
            out.call = Some(R630Js482Call::Track(st.track_cursor));
        }
        0x4D00 => {
            st.track_cursor = st.track_cursor.wrapping_add(1);
            if st.track_cursor > track_last {
                st.track_cursor = 0;
            }
            out.call = Some(R630Js482Call::Track(st.track_cursor));
        }
        0x5000 => {
            st.scene_cursor = st.scene_cursor.wrapping_add(1);
            if st.scene_cursor > scene_last {
                st.scene_cursor = 0;
            }
            out.call = Some(R630Js482Call::Scene(st.scene_cursor));
        }
        _ => {}
    }
    out
}

// --- sub_489F40 -----------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
struct R630Js489Node {
    text: Option<&'static [u8]>,
    flags: u8,
    peer_flags: u8,
    peer_width: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R630Js489Draw {
    mode: u8,
    color: u32,
    x: u32,
    width_minus_2: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R630Js489Out {
    ret: i32,
    draws: Vec<R630Js489Draw>,
}

/// Frame arguments used by the pinned code: p10/p14/p18/p1c are `[ebp+0x10/0x14/0x18/0x1C]`
/// (the decompiler's a7/a8/a9/a10); a5/a6/a11 are read by the surrounding contract only.
fn r630js_489f40_model(
    nodes: &[R630Js489Node],
    a4: u32,
    g9e6d54: u32,
    p10: u32,
    p14: u32,
    p18: u32,
    p1c: u32,
) -> R630Js489Out {
    let mut draws = Vec::new();
    let mut x = a4;
    let mut idx: u32 = 0;
    for n in nodes {
        if n.text.is_some() {
            let mut color = if p10 != 0 || p14 == idx { p1c } else { p18 };
            if (n.flags & R630JS_489F40_NODE_HIDE_BIT) != 0
                && (g9e6d54 & R630JS_489F40_GLOBAL_HIDE_BIT) == 0
            {
                color = 0xFFFF_FFFF;
            } else {
                color |= 0xFF00_0000;
            }
            let mode = if n.peer_flags & R630JS_489F40_MODE0_BIT != 0 {
                0
            } else if n.peer_flags & R630JS_489F40_MODE2_BIT != 0 {
                2
            } else {
                1
            };
            let xarg = match mode {
                0 => x,
                2 => x.wrapping_add(n.peer_width / 2),
                _ => x.wrapping_add(n.peer_width),
            };
            draws.push(R630Js489Draw {
                mode,
                color,
                x: xarg,
                width_minus_2: n.peer_width.wrapping_sub(2),
            });
        }
        x = x.wrapping_add(n.peer_width).wrapping_add(1);
        idx += 1;
    }
    let ret = if idx == 0 { 0 } else { (idx - 1) as i32 };
    R630Js489Out { ret, draws }
}

// --- sub_4EEA10 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js4EEASrc {
    V13,
    V12,
    V11,
    V10,
}

fn r630js_4eea10_offsets(sel: u8) -> [u32; 3] {
    let d = 4 * u32::from(sel);
    [
        R630JS_4EEA10_BASE13 + d,
        R630JS_4EEA10_BASE12 + d,
        R630JS_4EEA10_BASE11 + d,
    ]
}

fn r630js_4eea10_model(alphas: &[u8; 256]) -> (u8, Vec<(u16, R630Js4EEASrc)>) {
    let mut chosen = Vec::new();
    for i in 0..256usize {
        let a = alphas[i];
        let src = if a < R630JS_4EEA10_ALPHA_40 {
            Some(R630Js4EEASrc::V13)
        } else if a < R630JS_4EEA10_ALPHA_80 {
            Some(R630Js4EEASrc::V12)
        } else if a < R630JS_4EEA10_ALPHA_C4 {
            Some(R630Js4EEASrc::V11)
        } else if a != 0xFF {
            Some(R630Js4EEASrc::V10)
        } else {
            None
        };
        if let Some(s) = src {
            chosen.push((i as u16, s));
        }
    }
    (R630JS_4EEA10_IN_RET, chosen)
}

// --- sub_564869 -----------------------------------------------------------------

fn r630js_564869_model(dst_align: usize, src: &[u8]) -> (Vec<u8>, Vec<usize>) {
    let mut dst = vec![0u8; dst_align + src.len()];
    let mut blocks = Vec::new();
    let mut d = dst_align;
    let mut s = 0usize;
    let mut n = src.len() as i32;
    let mut copy = |dst: &mut Vec<u8>, d: &mut usize, s: &mut usize, n: &mut i32, cnt: usize| {
        dst[*d..*d + cnt].copy_from_slice(&src[*s..*s + cnt]);
        *d += cnt;
        *s += cnt;
        *n -= cnt as i32;
    };
    if d & 7 != 0 {
        if d & 1 != 0 && n >= 1 {
            blocks.push(1);
            copy(&mut dst, &mut d, &mut s, &mut n, 1);
        }
        if d & 2 != 0 && n >= 2 {
            blocks.push(2);
            copy(&mut dst, &mut d, &mut s, &mut n, 2);
        }
        if d & 4 != 0 && n >= 4 {
            blocks.push(4);
            copy(&mut dst, &mut d, &mut s, &mut n, 4);
        }
    }
    let mut i = n - 128;
    while i >= 0 {
        blocks.push(128);
        copy(&mut dst, &mut d, &mut s, &mut n, 128);
        i -= 128;
    }
    let mut j = i + 96;
    while j >= 0 {
        blocks.push(32);
        copy(&mut dst, &mut d, &mut s, &mut n, 32);
        j -= 32;
    }
    let mut k = j + 24;
    while k >= 0 {
        blocks.push(8);
        copy(&mut dst, &mut d, &mut s, &mut n, 8);
        k -= 8;
    }
    let mut rem = k + 8;
    if rem != 0 {
        if rem >= 4 {
            blocks.push(4);
            copy(&mut dst, &mut d, &mut s, &mut n, 4);
            rem -= 4;
        }
        if rem >= 2 {
            blocks.push(2);
            copy(&mut dst, &mut d, &mut s, &mut n, 2);
            rem -= 2;
        }
        if rem != 0 {
            blocks.push(1);
            copy(&mut dst, &mut d, &mut s, &mut n, 1);
        }
    }
    assert_eq!(s, src.len());
    assert_eq!(d, dst_align + src.len());
    (dst[dst_align..].to_vec(), blocks)
}

// --- sub_5061F0 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R630Js506Obj {
    w0a: u32,
    w0c: u32,
    w62: u32,
    w64: u32,
    w68: u16,
    w6c: u32,
    w6e: u32,
    w7c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js506Event {
    FirstPaint {
        push: u32,
        ecx: u32,
        ebx: i32,
        edx: u32,
        eax: u32,
    },
    SecondPaint {
        push: u32,
        eax: i32,
        edx: i32,
        ecx: i32,
        ebx: i32,
    },
    LabelPicked(u32),
    TailArgs {
        ecx: u32,
        ebx: i32,
        edx: i32,
    },
    Call534620(u32),
    Call536110(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R630Js506Out {
    word_5be930: u16,
    label_ea: u32,
    ret: u32,
}

#[derive(Clone, Copy)]
struct R630Js506In {
    obj: R630Js506Obj,
    a3: u32,
    a2: u32,
    v4aa4c0_first: u32,
    v4aa4c0_second: u32,
    has_paint1: bool,
    ec990: u32,
    c490430: u32,
    g8287c0: u8,
    w7c_word: u16,
    g8288c0: u32,
    has_paint2: bool,
    g5b926c: u32,
    g5b9256: u32,
    v4aa380_g90: u32,
    ret534620: i32,
}

fn r630js_5061f0_model(inp: &R630Js506In, events: &mut Vec<R630Js506Event>) -> R630Js506Out {
    let word = inp.v4aa4c0_first.wrapping_sub(R630JS_5061F0_PRINTF_SUB) as u16;
    if inp.has_paint1 {
        let edx = (inp.obj.w0a >> 16) as i32;
        let ebx0 = word as i16 as i32;
        let eax0 = (inp.obj.w62 >> 16) as i32;
        let ebx = eax0
            .wrapping_add(edx)
            .wrapping_sub(ebx0.wrapping_add(R630JS_5061F0_DEPTH_BIAS as i32));
        events.push(R630Js506Event::FirstPaint {
            push: R630JS_5061F0_PUSH_1,
            ecx: R630JS_5061F0_ECX_ARG,
            ebx,
            edx: R630JS_5061F0_EDX_ARG,
            eax: inp.v4aa4c0_second.wrapping_add(R630JS_5061F0_COLOR_ADD),
        });
    }
    if inp.obj.w68 != 0 || inp.w7c_word != 0 || inp.g8288c0 != 0 {
        events.push(R630Js506Event::SecondPaint {
            push: R630JS_5061F0_PUSH_2,
            eax: (inp.obj.w0a >> 16) as i32,
            edx: (inp.obj.w0c >> 16) as i32,
            ecx: (inp.obj.w64 >> 16) as i32,
            ebx: (inp.obj.w62 >> 16) as i32,
        });
    }
    let label_ea = if inp.ec990 != 0 && inp.c490430 == 0 && (inp.g8287c0 & 1) == 0 {
        R630JS_5061F0_LABEL_A
    } else {
        R630JS_5061F0_LABEL_B
    };
    events.push(R630Js506Event::LabelPicked(label_ea));
    let (ecx, ebx, edx) = if inp.has_paint2 {
        (
            inp.a3.wrapping_shl(24).wrapping_add(0x00FF_FFFF),
            (inp.obj.w6c >> 16) as i32,
            (inp.obj.w6e >> 16) as i32,
        )
    } else {
        (
            inp.v4aa380_g90.wrapping_shl(24).wrapping_add(0x00FF_FFFF),
            (inp.g5b926c >> 16) as i32,
            ((inp.g5b9256 >> 16) as i32).wrapping_add(R630JS_5061F0_COLOR_ADD as i32),
        )
    };
    events.push(R630Js506Event::TailArgs { ecx, ebx, edx });
    events.push(R630Js506Event::Call534620(label_ea));
    events.push(R630Js506Event::Call536110(
        inp.ret534620 as i16 as i32 as u32,
    ));
    R630Js506Out {
        word_5be930: word,
        label_ea,
        ret: inp.a2,
    }
}

// --- sub_55FCA0 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R630Js55State {
    color: u8,
    stride: i32,
    init_a: u32,
    init_b: u32,
    init_c: u32,
    f08: i32,
    f10: i32,
    f0c: i32,
    f14: i32,
    fd8: u32,
    ptr: u32,
    fd4: i32,
}

fn r630js_55fca0_model(
    a1: u32,
    st: &mut R630Js55State,
    thresholds: &mut std::collections::BTreeMap<u32, u32>,
    bytes: &mut std::collections::BTreeMap<u32, u8>,
) -> u32 {
    use std::collections::BTreeMap;
    let color = st.color;
    let v1 = st.stride.wrapping_mul(2);
    if a1 != 0 {
        st.f08 = st.init_a as i32;
        st.f10 = (st.init_b as i32).wrapping_sub(1);
        st.f0c = 0;
        st.f14 = st.init_c as i32;
    }
    let read = |m: &BTreeMap<u32, u32>, a: u32| -> u32 {
        *m.get(&a)
            .unwrap_or_else(|| panic!("unmapped threshold read at {:#x}", a))
    };
    let mut idx = st.f08;
    let mut val = st.fd8;
    let mut step = st.f14;
    let mut ptr = st.ptr;
    let mut off = st.fd4;
    let v16 = st.f10;
    let mut mark: u32 = 0;
    if idx <= v16 {
        loop {
            if val >= read(thresholds, ptr) {
                idx = idx.wrapping_add(1);
                ptr = ptr.wrapping_add(4);
                off = off.wrapping_add(1);
                val = val.wrapping_add(step as u32);
                step = step.wrapping_add(v1);
                if idx <= v16 {
                    continue;
                }
                break;
            } else {
                if idx > st.f08 {
                    st.ptr = ptr;
                    st.fd4 = off;
                    st.fd8 = val;
                    st.f14 = step;
                    st.f08 = idx;
                }
                mark = 1;
                break;
            }
        }
        while idx <= v16 && val < read(thresholds, ptr) {
            idx = idx.wrapping_add(1);
            off = off.wrapping_add(1);
            thresholds.insert(ptr, val);
            ptr = ptr.wrapping_add(4);
            val = val.wrapping_add(step as u32);
            bytes.insert(off.wrapping_sub(1) as u32, color);
            step = step.wrapping_add(v1);
        }
    }
    let mut ebx = mark;
    let v15 = st.f0c;
    let mut v7 = st.f08.wrapping_sub(1);
    let mut v8 = st.ptr.wrapping_sub(4);
    let mut v9 = st.f14.wrapping_sub(v1);
    let mut v11 = st.fd8.wrapping_sub(v9 as u32);
    let mut v10 = st.fd4.wrapping_sub(1);
    if ebx == 0 {
        loop {
            if v7 < v15 {
                break;
            }
            if v11 < read(thresholds, v8) {
                ebx = 1;
                st.ptr = v8;
                st.fd4 = v10;
                st.fd8 = v11;
                st.f14 = v9;
                st.f08 = v7;
                break;
            }
            v8 = v8.wrapping_sub(4);
            v10 = v10.wrapping_sub(1);
            v9 = v9.wrapping_sub(v1);
            v7 = v7.wrapping_sub(1);
            v11 = v11.wrapping_sub(v9 as u32);
        }
    }
    while v7 >= v15 && v11 < read(thresholds, v8) {
        v7 = v7.wrapping_sub(1);
        v10 = v10.wrapping_sub(1);
        v9 = v9.wrapping_sub(v1);
        thresholds.insert(v8, v11);
        v8 = v8.wrapping_sub(4);
        v11 = v11.wrapping_sub(v9 as u32);
        bytes.insert(v10.wrapping_add(1) as u32, color);
    }
    ebx
}

// --- sub_5752E0 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct R630Js575Wait {
    /// sub_5467E0(0) result: true -> 54A830 spin wait, false -> 546790 SleepEx.
    main_thread: bool,
    /// 54A830 / 546790 reported failure (sets dword_5C39FC = 1).
    fail: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js575Step {
    Wait { n: u32, main_thread: bool },
    Append { n: u32, src: u32 },
    Mark,
    Find { str_ea: u32, flag: u32 },
    Tail { n: u32 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct R630Js575Out {
    ret: bool,
    gate: u32,
    g5c78a0: u32,
    steps: Vec<R630Js575Step>,
}

#[allow(clippy::too_many_arguments)]
fn r630js_5752e0_model(
    a1: u32,
    g5c397c: u32,
    g5c78a0_in: u32,
    gate_in: u32,
    waits: &mut dyn Iterator<Item = R630Js575Wait>,
    append: &mut dyn FnMut(u32, u32, u32, &mut u32),
    mark: &mut dyn FnMut(u32),
    find_result: bool,
    tail_result: u32,
) -> R630Js575Out {
    let mut g78a0 = g5c78a0_in;
    let mut gate = gate_in;
    let mut steps = Vec::new();
    if g78a0 == 0 {
        g78a0 = g5c397c / R630JS_5752E0_DIV4;
    }
    let mut done = |ret: bool, gate: u32, g: u32, steps: Vec<R630Js575Step>| R630Js575Out {
        ret,
        gate,
        g5c78a0: g,
        steps,
    };
    if gate != 0 {
        return done(false, gate, g78a0, steps);
    }
    let big = g5c397c.wrapping_mul(3) / 2;
    let mut do_wait = |n: u32, gate: &mut u32, steps: &mut Vec<R630Js575Step>| -> bool {
        let w = waits.next().expect("missing scripted wait");
        steps.push(R630Js575Step::Wait {
            n,
            main_thread: w.main_thread,
        });
        if w.fail {
            *gate = 1;
            true
        } else {
            false
        }
    };
    if do_wait(big, &mut gate, &mut steps) {
        return done(false, gate, g78a0, steps);
    }
    steps.push(R630Js575Step::Append {
        n: R630JS_5752E0_PLUS_LEN,
        src: R630JS_5752E0_PLUS_STR_EA,
    });
    append(
        a1,
        R630JS_5752E0_PLUS_LEN,
        R630JS_5752E0_PLUS_STR_EA,
        &mut gate,
    );
    if gate != 0 {
        return done(false, gate, g78a0, steps);
    }
    if do_wait(big, &mut gate, &mut steps) {
        return done(false, gate, g78a0, steps);
    }
    steps.push(R630Js575Step::Append {
        n: R630JS_5752E0_ATE_LEN,
        src: R630JS_5752E0_ATE_STR_EA,
    });
    append(
        a1,
        R630JS_5752E0_ATE_LEN,
        R630JS_5752E0_ATE_STR_EA,
        &mut gate,
    );
    if gate != 0 {
        return done(false, gate, g78a0, steps);
    }
    if do_wait(g78a0, &mut gate, &mut steps) {
        return done(false, gate, g78a0, steps);
    }
    mark(a1);
    steps.push(R630Js575Step::Mark);
    steps.push(R630Js575Step::Find {
        str_ea: R630JS_5752E0_AT_STR_EA,
        flag: 0,
    });
    if !find_result {
        return done(false, gate, g78a0, steps);
    }
    steps.push(R630Js575Step::Tail {
        n: g5c397c.wrapping_mul(2),
    });
    done(tail_result == 0, gate, g78a0, steps)
}

// --- sub_46D4A0 -----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R630Js46State {
    g43c: u32,
    g440: u32,
    g520: u32,
    g524: u32,
    g528: u32,
    g518: u32,
    g51c: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
struct R630Js46Inputs {
    d2f0_sets_g43c: bool,
    swap_mouse_true: bool,
    coop_create_error: bool,
    set_format_error: bool,
    ef20_zero: bool,
    create_event_ok: bool,
    set_event_error: bool,
    set_coop_error: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R630Js46Event {
    Call46D2F0,
    SwapMouse(bool),
    CoopCreate,
    SetDataFormat,
    Call46EF20,
    CreateEventA,
    SetEvent,
    SetCoopLevel,
    Alloc32,
    RegisterHandler,
    Call46F020,
    Call46D6E0,
}

fn r630js_46d4a0_model(inp: &R630Js46Inputs, st: &mut R630Js46State) -> (i32, Vec<R630Js46Event>) {
    let mut ev = Vec::new();
    if st.g43c == 0 {
        ev.push(R630Js46Event::Call46D2F0);
        if !inp.d2f0_sets_g43c {
            return (0, ev);
        }
        st.g43c = 1;
    }
    if st.g440 == 0 {
        ev.push(R630Js46Event::SwapMouse(true));
        if inp.swap_mouse_true {
            st.g520 = 1;
        } else {
            st.g520 = 0;
            ev.push(R630Js46Event::SwapMouse(false));
        }
        ev.push(R630Js46Event::CoopCreate);
        if inp.coop_create_error {
            return (0, ev);
        }
        st.g440 = 1;
        ev.push(R630Js46Event::SetDataFormat);
        if inp.set_format_error {
            return (0, ev);
        }
        ev.push(R630Js46Event::Call46EF20);
        if inp.ef20_zero {
            return (0, ev);
        }
        ev.push(R630Js46Event::CreateEventA);
        if !inp.create_event_ok {
            return (0, ev);
        }
        st.g524 = 1;
        ev.push(R630Js46Event::SetEvent);
        if inp.set_event_error {
            return (0, ev);
        }
        ev.push(R630Js46Event::SetCoopLevel);
        if inp.set_coop_error {
            return (0, ev);
        }
        st.g528 = 1;
        ev.push(R630Js46Event::Alloc32);
        ev.push(R630Js46Event::RegisterHandler);
    }
    if st.g440 != 0 {
        ev.push(R630Js46Event::Call46F020);
    }
    st.g518 = 0;
    st.g51c = 0;
    ev.push(R630Js46Event::Call46D6E0);
    (1, ev)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn obs32(label: &str) -> [u32; 7] {
        R630JS_U32_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    fn obs16(label: &str) -> [u16; 7] {
        R630JS_U16_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    fn obs8(label: &str) -> [u8; 7] {
        R630JS_U8_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .vals
    }

    fn obsstr(label: &str) -> &'static [u8] {
        R630JS_STR_OBS
            .iter()
            .find(|o| o.label == label)
            .unwrap_or_else(|| panic!("missing obs {}", label))
            .bytes
    }

    #[test]
    fn r630js_code_pins_total() {
        assert_eq!(R630JS_FUNCS.len(), 12);
        assert_eq!(R630JS_PIN_DUMPS_AGREE, 7);
        assert_eq!(R630JS_DUMPS.len(), 7);
        assert_eq!(R630JS_U32_OBS.len(), 58);
        assert_eq!(R630JS_U16_OBS.len(), 1);
        assert_eq!(R630JS_U8_OBS.len(), 2);
        assert_eq!(R630JS_STR_OBS.len(), 5);
        let mut total = 0u32;
        let mut names = std::collections::BTreeSet::new();
        for f in R630JS_FUNCS.iter() {
            assert!((382..=390).contains(&f.size), "{} size", f.name);
            assert_eq!(f.sha256.len(), 64, "{} sha", f.name);
            assert!(f.test.starts_with("r630js_"), "{} test", f.name);
            assert!(names.insert(f.name), "duplicate {}", f.name);
            total += u32::from(f.size);
        }
        assert_eq!(total, R630JS_TOTAL_BYTES);
        assert_eq!(R630JS_TOTAL_BYTES, 4635);
        assert_eq!(
            R630JS_FUNCS[0].sha256,
            "2112267e107b846ae3fe61bf95d7fc1882fb74a82a502a8f281d6a4c7e3e04d4"
        );
        assert_eq!(R630JS_FUNCS[0].fnv64, 0x7771_B97D_B38E_C987);
        assert_eq!(
            R630JS_FUNCS[11].sha256,
            "42f33a8e7a08563b69a0ae8169baef0683857045443e3ef6c5987ce2f5660c67"
        );
        assert_eq!(R630JS_FUNCS[11].fnv64, 0x0A53_5B70_3DDF_CC64);
    }

    #[test]
    fn r630js_414d80_roll_branch() {
        assert_eq!(obs32("414D80.87EE74"), [0; 7]);
        assert_eq!(R630JS_414D80_RAND_MOD, 100);
        assert_eq!(R630JS_414D80_ROLL_MAX, 50);
        assert_eq!(R630JS_414D80_LIMIT, 14);
        assert_eq!(R630JS_414D80_OBJ_STRIDE, 0x5b0);
        assert_eq!(R630JS_414D80_OBJ_INNER, 0x1e8);

        let a = r630js_414d80_model(0, 50, 50, true, true);
        assert_eq!(a.early, None);
        assert_eq!(a.branch, Some(R630Js414Branch::Roll50));
        assert_eq!(
            a.events,
            vec![
                "413e80",
                "413da0(0)",
                "413550(42)",
                "413a80(36)",
                "4140e0",
                "413330(1)",
                "413da0(1)",
                "413330(0)"
            ]
        );

        let b = r630js_414d80_model(0, 51, 51, false, false);
        assert_eq!(b.early, None);
        assert_eq!(b.branch, Some(R630Js414Branch::RollGt50));
        assert_eq!(
            b.events,
            vec![
                "413e80",
                "413550(42)",
                "413a80(36)",
                "41d060",
                "413f90(1)",
                "413330(1)",
                "413ef0",
                "413f20",
                "413a80(123)",
                "413f90(0)",
                "413330(0)"
            ]
        );

        // Second roll <= 50: straight to 413DA0(a1,1); has_4132e0 and roll1 are not used.
        let c = r630js_414d80_model(0, 51, 50, false, true);
        assert_eq!(c.branch, Some(R630Js414Branch::RollGt50));
        assert_eq!(c.events[6], "413da0(1)");
        assert!(!c.events.contains(&"413ef0"));
        assert!(!c.events.contains(&"413a80(38)"));
        // Second roll > 50 and 4132E0(1) true picks 38; false picks 123.
        let d = r630js_414d80_model(0, 51, 51, false, true);
        assert!(d.events.contains(&"413a80(38)"));
        assert!(!d.events.contains(&"413a80(123)"));
        let e = r630js_414d80_model(0, 50, 51, true, true);
        assert!(e.events.contains(&"413ef0"));
        assert!(!e.events.contains(&"413f90(0)"));

        // dword_87EE74 + 3 >= 14 returns immediately with no calls.
        let early = r630js_414d80_model(11, 0, 0, true, true);
        assert_eq!(early.early, Some(14));
        assert_eq!(early.branch, None);
        assert!(early.events.is_empty());
        let tenth = r630js_414d80_model(10, 50, 0, false, false);
        assert_eq!(tenth.early, None);
        assert_eq!(tenth.branch, Some(R630Js414Branch::Roll50));
    }

    #[test]
    fn r630js_4f3e40_cancel_push() {
        assert_eq!(obs32("4F3E40.59A48D_f32"), [0x3F00_0000; 7]);
        assert_eq!(f32::from_bits(obs32("4F3E40.59A48D_f32")[0]), 0.5);
        assert_eq!(R630JS_4F3E40_MAGIC_1C8, 0x30001);
        assert_eq!(R630JS_4F3E40_V8_DWORDS, 20);
        assert_eq!(R630JS_4F3E40_CLASS_MASK, 0x1f);
        assert_eq!(R630JS_4F3E40_CLASS_SPECIAL, 14);

        let mut early = R630Js4FState {
            b7: 1,
            ..Default::default()
        };
        assert_eq!(
            r630js_4f3e40_model(&mut early, 0, None, 0, 0.0),
            R630Js4FPath::Early7
        );
        assert_eq!(
            early,
            R630Js4FState {
                b7: 1,
                ..Default::default()
            }
        );

        let base = R630Js4FState {
            pos: [1, 2, 3],
            f14: 2.0f32.to_bits(),
            f18: 4.0f32.to_bits(),
            f1c: (-1.0f32).to_bits(),
            f20: 3.0f32.to_bits(),
            saved: [7, 8, 9],
            ..Default::default()
        };
        let mut s = base;
        // v8[16] == 0 forces the fallback class and enters the canonical block.
        let path = r630js_4f3e40_model(&mut s, 0, None, 0, 10.0);
        assert_eq!(path, R630Js4FPath::Canonical);
        assert_eq!(s.f1ac, 5.0f32.to_bits());
        assert_eq!(s.f1c8, 0x30001);
        assert_eq!(s.f1a8, 0);
        assert_eq!(s.f1bc, [1, 2, 3]);
        assert_eq!(f32::from_bits(s.f1b0), -3.0);
        assert_eq!(f32::from_bits(s.f1b4), -6.0);
        assert_eq!(f32::from_bits(s.f1b8), 1.5);
        assert_eq!(s.pos, [7, 8, 9]);
        assert_eq!(s.f14, 0);
        assert_eq!(s.f1c, 0);

        // Class 0x10 & 0x1F is not 0/14 and v8[19] == 0 -> leave the object untouched.
        let mut no_data = base;
        assert_eq!(
            r630js_4f3e40_model(&mut no_data, 1, Some(0x10), 0, 10.0),
            R630Js4FPath::NoData
        );
        assert_eq!(no_data, base);

        // 0x2E & 0x1F == 14, 0x20 & 0x1F == 0, and v8[19] != 0 all enter the block.
        for (v8_16, class, v8_19) in [(1u32, 0x2eu8, 0u32), (1, 0x20, 0), (1, 1, 1), (0, 0x10, 1)] {
            let mut t = base;
            assert_eq!(
                r630js_4f3e40_model(&mut t, v8_16, Some(class), v8_19, 10.0),
                R630Js4FPath::Canonical
            );
            assert_eq!(t.f1ac, 5.0f32.to_bits());
        }

        // dword[a1+0x1ac] != 0 skips the canonical block but still copies the saved
        // position and zeroes a1+0x14 / a1+0x1c.
        let mut nonzero = base;
        nonzero.f1ac = 0x1234;
        nonzero.f1c8 = 0x55;
        let path = r630js_4f3e40_model(&mut nonzero, 0, None, 0, 10.0);
        assert_eq!(path, R630Js4FPath::Canonical);
        assert_eq!(nonzero.f1ac, 0x1234);
        assert_eq!(nonzero.f1c8, 0x55);
        assert_eq!(nonzero.f1a8, 0);
        assert_eq!(nonzero.f1b0, 0);
        assert_eq!(nonzero.pos, [7, 8, 9]);
        assert_eq!(nonzero.f14, 0);
        assert_eq!(nonzero.f1c, 0);

        let mut tail = base;
        tail.b6 = 1;
        tail.b1f9 = 2;
        assert_eq!(
            r630js_4f3e40_model(&mut tail, 0, None, 0, 10.0),
            R630Js4FPath::Tail417260
        );
        let mut no_tail = base;
        no_tail.b6 = 0;
        no_tail.b1f9 = 2;
        assert_eq!(
            r630js_4f3e40_model(&mut no_tail, 0, None, 0, 10.0),
            R630Js4FPath::Canonical
        );
    }

    #[test]
    fn r630js_445560_channel_table() {
        assert_eq!(obs32("445560.7C4D44"), [8; 7]);
        let ch_a = obs32("445560.853B94");
        let ch_b = obs32("445560.853B90");
        for d in 0..7 {
            assert_eq!(ch_a[d] != 0, d != 5, "853B94 dump {}", d);
            assert_eq!(ch_b[d] != 0, d != 5, "853B90 dump {}", d);
        }
        for i in 0..8 {
            let row = obs32(&format!("445560.661A88_{}", i));
            for d in 0..7 {
                assert_eq!(row[d] == 0, d == 5, "slot {} dump {}", i, d);
            }
            assert!(row[0] > 0x0066_0000 && row[0] < 0x0067_0000);
        }
        assert_eq!(R630JS_445560_FLAG_BYTE, 0x1f8);
        assert_eq!(R630JS_445560_CH_A, 0x0085_3B94);
        assert_eq!(R630JS_445560_CH_B, 0x0085_3B90);
        assert_eq!(obs32("445560.obj0_1F8")[0], 5);

        let mut o = R630Js445Obj {
            f1f8: obs32("445560.obj0_1F8")[0] as u8,
            ..Default::default()
        };
        o.f580 = obs32("445560.obj0_580")[0];
        o.f58c = obs32("445560.obj0_58C")[0];
        o.f590 = obs32("445560.obj0_590")[0];
        o.f594 = obs32("445560.obj0_594")[0];
        o.f598 = obs32("445560.obj0_598")[0];
        o.f59c = obs32("445560.obj0_59C")[0];
        o.f5a0 = obs32("445560.obj0_5A0")[0];
        o.f5a4 = obs32("445560.obj0_5A4")[0];

        let (ret, calls) = r630js_445560_model(1, &[o]);
        assert_eq!(ret, 1);
        assert_eq!(
            calls,
            vec![
                R630Js445Call {
                    ch: R630Js445Ch::A,
                    kind: 6,
                    arg: o.f580
                },
                R630Js445Call {
                    ch: R630Js445Ch::A,
                    kind: 21,
                    arg: 0x448520
                },
                R630Js445Call {
                    ch: R630Js445Ch::B,
                    kind: 25,
                    arg: o.f58c
                },
                R630Js445Call {
                    ch: R630Js445Ch::A,
                    kind: 30,
                    arg: o.f594
                },
                R630Js445Call {
                    ch: R630Js445Ch::A,
                    kind: 30,
                    arg: o.f590
                },
                R630Js445Call {
                    ch: R630Js445Ch::A,
                    kind: 40,
                    arg: o.f5a0
                },
                R630Js445Call {
                    ch: R630Js445Ch::A,
                    kind: 50,
                    arg: o.f5a4
                },
                R630Js445Call {
                    ch: R630Js445Ch::B,
                    kind: 30,
                    arg: o.f598
                },
                R630Js445Call {
                    ch: R630Js445Ch::B,
                    kind: 100,
                    arg: 0x44E620
                },
                R630Js445Call {
                    ch: R630Js445Ch::B,
                    kind: 30,
                    arg: o.f59c
                },
            ]
        );
        assert_eq!(calls.len(), 10);
        assert_eq!(
            calls[2],
            R630Js445Call {
                ch: R630Js445Ch::B,
                kind: 25,
                arg: o.f58c
            }
        );

        let mut o0 = o;
        o0.f1f8 = 0;
        let (_, c0) = r630js_445560_model(1, &[o0]);
        assert_eq!(c0.len(), 9);
        assert!(!c0
            .iter()
            .any(|c| c.kind == 25 || (c.kind == 100 && c.arg == 0x44E380)));
        let mut o25 = o;
        o25.f1f8 = 0x0c;
        let (_, c25) = r630js_445560_model(1, &[o25]);
        assert_eq!(c25.len(), 10);
        let mut o100 = o;
        o100.f1f8 = 0x20;
        let (_, c100) = r630js_445560_model(1, &[o100]);
        assert_eq!(c100.len(), 10);
        assert_eq!(
            c100[7],
            R630Js445Call {
                ch: R630Js445Ch::B,
                kind: 100,
                arg: 0x44E380
            }
        );
        let mut oboth = o;
        oboth.f1f8 = 0x0c | 0x20;
        let (_, cboth) = r630js_445560_model(2, &[oboth, oboth]);
        assert_eq!(cboth.len(), 22);
        assert_eq!(cboth.iter().filter(|c| c.kind == 25).count(), 2);
        assert_eq!(
            cboth
                .iter()
                .filter(|c| c.kind == 100 && c.arg == 0x44E380)
                .count(),
            2
        );
        assert_eq!(r630js_445560_model(0, &[]).0, 0);
        assert!(r630js_445560_model(0, &[]).1.is_empty());
    }

    fn run_429ff0(g: u32, s52: u32, a1: u32, rolls: &[u32]) -> (u32, usize) {
        let mut it = rolls.iter();
        let mut used = 0usize;
        let mut s = || s52;
        let ret = {
            let mut rng = |m: u32| {
                let v = *it.next().expect("missing roll");
                assert!(m == 1 || v < m, "roll {} out of range mod {}", v, m);
                used += 1;
                v
            };
            r630js_429ff0_model(a1, g, &mut s, &mut rng)
        };
        (ret, used)
    }

    #[test]
    fn r630js_429ff0_pool_decisions() {
        assert_eq!(obs32("429FF0.7C4BEC"), [0; 7]);
        assert_eq!(R630JS_429FF0_RET_A, 33);
        assert_eq!(R630JS_429FF0_RET_B, 32);
        assert_eq!(R630JS_429FF0_RET_41, 41);
        assert_eq!(R630JS_429FF0_RET_18, 18);
        assert_eq!(R630JS_429FF0_RET_28, 28);
        let cases: &[(u32, u32, u32, &[u32], u32, usize)] = &[
            (1, 0, 1, &[50], 33, 1),
            (1, 0, 1, &[51], 32, 1),
            (1, 2, 2, &[50], 34, 1),
            (1, 2, 2, &[51], 41, 1),
            (1, 7, 3, &[], 35, 0),
            (0, 2, 1, &[], 18, 0),
            (0, 2, 2, &[], 28, 0),
            (0, 2, 3, &[], 28, 0),
            (0, 0, 1, &[2], 18, 1),
            (0, 0, 1, &[0], 16, 1),
            (0, 1, 1, &[2, 50], 20, 2),
            (0, 1, 1, &[2, 51], 28, 2),
            (2, 1, 1, &[2, 51], 20, 2),
            (0, 0, 0, &[50], 19, 1),
            (0, 0, 0, &[51], 28, 1),
            (0, 0, 2, &[1], 20, 1),
            (0, 0, 2, &[0], 19, 1),
            (0, 3, 3, &[1, 50], 21, 2),
            (0, 3, 3, &[1, 51], 28, 2),
            (2, 3, 3, &[1, 51], 21, 2),
            (0, 0, 3, &[1], 22, 1),
            (0, 4, 4, &[50], 23, 1),
            (0, 4, 4, &[51], 28, 1),
            (0, 0, 4, &[50], 23, 0),
            (0, 0, 4, &[], 23, 0),
            (0, 0, 5, &[], 24, 0),
        ];
        for &(g, s52, a1, rolls, want, used) in cases {
            let (ret, got_used) = run_429ff0(g, s52, a1, rolls);
            assert_eq!(ret, want, "g={} s52={} a1={} rolls={:?}", g, s52, a1, rolls);
            assert_eq!(got_used, used, "g={} s52={} a1={}", g, s52, a1);
        }
    }

    #[test]
    fn r630js_482b70_switch_cursor() {
        assert_eq!(obs32("482B70.726E50"), [0; 7]);
        assert_eq!(obs32("482B70.726E58"), [0; 7]);
        assert_eq!(obs32("482B70.5B761C"), [0xFFFF_FFFF; 7]);
        assert_eq!(obs32("482B70.5B7614"), [0; 7]);
        assert_eq!(obs32("482B70.726CF0"), [5; 7]);
        assert_eq!(R630JS_482B70_PREV_SCENE, 0x4800);
        assert_eq!(R630JS_482B70_PREV_TRACK, 0x4B00);
        assert_eq!(R630JS_482B70_NEXT_TRACK, 0x4D00);
        assert_eq!(R630JS_482B70_NEXT_SCENE, 0x5000);

        let base = R630Js482State {
            scene_count: 0,
            scene_cursor: -1,
            track_count: 5,
            track_cursor: 0,
        };
        let mut s = base;
        let out = r630js_482b70_model(0x0d, &mut s, &[]);
        assert_eq!(out.ret, 1);
        assert_eq!(out.set_slot, None);
        assert_eq!(s, base);
        for (a1, want) in [
            (0x0c, 0),
            (0x0e, 0),
            (0x1b, 3),
            (0x4a00, 0),
            (0x4c00, 0),
            (0x4e00, 0),
            (0x5001, 0),
        ] {
            let mut t = base;
            let out = r630js_482b70_model(a1, &mut t, &[]);
            assert_eq!(out.ret, want, "a1 {:#x}", a1);
            assert_eq!(t, base, "a1 {:#x} must not move cursors", a1);
            assert!(out.call.is_none());
        }
        // Scene ring is empty in the dumps: --cursor wraps to -1 and calls Scene(-1).
        let mut s = base;
        let out = r630js_482b70_model(0x4800, &mut s, &[]);
        assert_eq!(out.ret, 0);
        assert_eq!(out.call, Some(R630Js482Call::Scene(-1)));
        assert_eq!(s.scene_cursor, -1);
        // Track ring has 5 entries and cursor 0: previous wraps to 4.
        let mut s = base;
        let out = r630js_482b70_model(0x4b00, &mut s, &[]);
        assert_eq!(out.call, Some(R630Js482Call::Track(4)));
        assert_eq!(s.track_cursor, 4);
        // Next track from 0 goes to 1.
        let mut s = base;
        let out = r630js_482b70_model(0x4d00, &mut s, &[]);
        assert_eq!(out.call, Some(R630Js482Call::Track(1)));
        assert_eq!(s.track_cursor, 1);
        // ... and from 4 wraps to 0.
        let mut s = R630Js482State {
            track_cursor: 4,
            ..base
        };
        let out = r630js_482b70_model(0x4d00, &mut s, &[]);
        assert_eq!(out.call, Some(R630Js482Call::Track(0)));
        assert_eq!(s.track_cursor, 0);
        // Next scene from the dumped -1 starts at 0.
        let mut s = base;
        let out = r630js_482b70_model(0x5000, &mut s, &[]);
        assert_eq!(out.call, Some(R630Js482Call::Scene(0)));
        assert_eq!(s.scene_cursor, 0);
        // Previous scene from 0 wraps to 2 when the ring has 3 entries.
        let mut s = R630Js482State {
            scene_count: 3,
            scene_cursor: 0,
            ..base
        };
        let out = r630js_482b70_model(0x4800, &mut s, &[]);
        assert_eq!(out.call, Some(R630Js482Call::Scene(2)));
        assert_eq!(s.scene_cursor, 2);

        let ptrs = [0xaa, 0, 0xcc];
        for (cursor, want) in [(-1, None), (0, Some(0)), (1, None), (2, Some(2)), (3, None)] {
            let mut s = R630Js482State {
                scene_count: 3,
                scene_cursor: cursor,
                ..base
            };
            let out = r630js_482b70_model(0x0d, &mut s, &ptrs);
            assert_eq!(out.ret, 1);
            assert_eq!(out.set_slot, want, "cursor {}", cursor);
        }
    }

    #[test]
    fn r630js_489f40_text_rows() {
        let v = obs32("489F40.9E6D54");
        assert_eq!(v, [0xfe2, 0xf78, 0xf7a, 0x11af, 0x11af, 0x918, 0x1650]);
        let bits: [u32; 7] = std::array::from_fn(|i| v[i] & 8);
        assert_eq!(bits, [0, 8, 8, 8, 8, 8, 0]);
        assert_eq!(R630JS_489F40_COLOR_ALPHA, 0xff);
        assert_eq!(R630JS_489F40_GLOBAL_HIDE_BIT, 8);
        assert_eq!(R630JS_489F40_NODE_HIDE_BIT, 2);
        assert_eq!(R630JS_489F40_CALL_ECX, 0x12);

        const AB: &[u8] = b"ab";
        const CD: &[u8] = b"cd";
        const EF: &[u8] = b"ef";
        const GH: &[u8] = b"gh";
        let nodes = [
            R630Js489Node {
                text: Some(AB),
                flags: 0,
                peer_flags: 0,
                peer_width: 10,
            },
            R630Js489Node {
                text: None,
                flags: 0,
                peer_flags: 0,
                peer_width: 4,
            },
            R630Js489Node {
                text: Some(CD),
                flags: 0,
                peer_flags: 1,
                peer_width: 8,
            },
            R630Js489Node {
                text: Some(EF),
                flags: 2,
                peer_flags: 4,
                peer_width: 6,
            },
            R630Js489Node {
                text: Some(GH),
                flags: 2,
                peer_flags: 0,
                peer_width: 5,
            },
        ];
        let out = r630js_489f40_model(&nodes, 100, 0xfe2, 0, 2, 0x1122_3344, 0xaa00_0000);
        assert_eq!(out.ret, 4);
        assert_eq!(
            out.draws,
            vec![
                R630Js489Draw {
                    mode: 1,
                    color: 0xff22_3344,
                    x: 110,
                    width_minus_2: 8
                },
                R630Js489Draw {
                    mode: 0,
                    color: 0xff00_0000,
                    x: 116,
                    width_minus_2: 6
                },
                R630Js489Draw {
                    mode: 2,
                    color: 0xffff_ffff,
                    x: 128,
                    width_minus_2: 4
                },
                R630Js489Draw {
                    mode: 1,
                    color: 0xffff_ffff,
                    x: 137,
                    width_minus_2: 3
                },
            ]
        );
        // With the global bit 8 set (gstatecheck..dialog), nodes flagged 2 are not painted -1.
        let lit = r630js_489f40_model(&nodes, 100, 0xf78, 0, 2, 0x1122_3344, 0xaa00_0000);
        assert_eq!(lit.draws[2].color, 0xff22_3344);
        assert_eq!(lit.draws[3].color, 0xff22_3344);
        assert_eq!(lit.draws[0].color, 0xff22_3344);
        // p10 != 0 overrides every row's colour with p1c (then ORs FF000000 unless hidden).
        let over = r630js_489f40_model(&nodes, 100, 0, 1, 0, 0x1122_3344, 0x0000_0005);
        assert_eq!(over.draws[0].color, 0xff00_0005);
        assert_eq!(over.draws[1].color, 0xff00_0005);
        assert_eq!(over.draws[2].color, 0xffff_ffff);
        assert_eq!(over.draws[3].color, 0xffff_ffff);
        // Empty list -> 0; a single text-less node still advances the row (ret 0, no draw).
        let empty = r630js_489f40_model(&[], 0, 0, 0, 0, 0, 0);
        assert_eq!(empty.ret, 0);
        assert!(empty.draws.is_empty());
        let blank = r630js_489f40_model(
            &[R630Js489Node {
                text: None,
                flags: 0,
                peer_flags: 0,
                peer_width: 4,
            }],
            0,
            0,
            0,
            0,
            0,
            0,
        );
        assert_eq!(blank.ret, 0);
        assert!(blank.draws.is_empty());
    }

    #[test]
    fn r630js_4eea10_alpha_chain() {
        assert_eq!(r630js_4eea10_offsets(0), [0x8e4, 0x8a4, 0x864]);
        assert_eq!(r630js_4eea10_offsets(3), [0x8f0, 0x8b0, 0x870]);
        assert_eq!(R630JS_4EEA10_IN_RET, 255);
        assert_eq!(R630JS_4EEA10_ALPHA_40, 0x40);
        assert_eq!(R630JS_4EEA10_ALPHA_80, 0x80);
        assert_eq!(R630JS_4EEA10_ALPHA_C4, 0xc4);
        let pairs: [(u8, Option<R630Js4EEASrc>); 10] = [
            (0x00, Some(R630Js4EEASrc::V13)),
            (0x3f, Some(R630Js4EEASrc::V13)),
            (0x40, Some(R630Js4EEASrc::V12)),
            (0x7f, Some(R630Js4EEASrc::V12)),
            (0x80, Some(R630Js4EEASrc::V11)),
            (0xc3, Some(R630Js4EEASrc::V11)),
            (0xc4, Some(R630Js4EEASrc::V10)),
            (0xfe, Some(R630Js4EEASrc::V10)),
            (0xff, None),
            (0x81, Some(R630Js4EEASrc::V11)),
        ];
        for (alpha, want) in pairs {
            let mut alphas = [0xffu8; 256];
            alphas[7] = alpha;
            let (ret, chosen) = r630js_4eea10_model(&alphas);
            assert_eq!(ret, 255);
            match want {
                Some(s) => assert_eq!(chosen, vec![(7u16, s)], "alpha {:#x}", alpha),
                None => assert!(chosen.is_empty(), "alpha {:#x}", alpha),
            }
        }
        let mut alphas = [0u8; 256];
        for (i, a) in alphas.iter_mut().enumerate() {
            *a = i as u8;
        }
        let (ret, chosen) = r630js_4eea10_model(&alphas);
        assert_eq!(ret, 255);
        assert_eq!(chosen.len(), 255);
        assert_eq!(chosen[0], (0, R630Js4EEASrc::V13));
        assert_eq!(chosen[63], (63, R630Js4EEASrc::V13));
        assert_eq!(chosen[64], (64, R630Js4EEASrc::V12));
        assert_eq!(chosen[195], (195, R630Js4EEASrc::V11));
        assert_eq!(chosen[196], (196, R630Js4EEASrc::V10));
        assert_eq!(chosen[254], (254, R630Js4EEASrc::V10));
        assert!(!chosen.iter().any(|&(i, _)| i == 255));
    }

    #[test]
    fn r630js_564869_memcpy_blocks() {
        assert_eq!(R630JS_564869_BLOCK_128, 128);
        assert_eq!(R630JS_564869_BLOCK_32, 32);
        assert_eq!(R630JS_564869_BLOCK_8, 8);
        for align in 0..8usize {
            for &len in &[
                0usize, 1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 31, 32, 33, 63, 64, 95, 96, 97, 127, 128,
                129, 130, 255, 256, 257, 300, 383, 511, 512,
            ] {
                let src: Vec<u8> = (0..len)
                    .map(|i| (i as u8).wrapping_mul(37).wrapping_add(11))
                    .collect();
                let (dst, blocks) = r630js_564869_model(align, &src);
                assert_eq!(dst, src, "align {} len {}", align, len);
                assert_eq!(blocks.iter().sum::<usize>(), len);
                assert_eq!(blocks, {
                    // Same block decomposition derived from the pinned loop shapes.
                    let mut want = Vec::new();
                    let mut d = align as i32;
                    let mut n = len as i32;
                    if d & 7 != 0 {
                        if d & 1 != 0 && n >= 1 {
                            want.push(1);
                            d += 1;
                            n -= 1;
                        }
                        if d & 2 != 0 && n >= 2 {
                            want.push(2);
                            d += 2;
                            n -= 2;
                        }
                        if d & 4 != 0 && n >= 4 {
                            want.push(4);
                            d += 4;
                            n -= 4;
                        }
                    }
                    let mut i = n - 128;
                    while i >= 0 {
                        want.push(128);
                        i -= 128;
                    }
                    let mut j = i + 96;
                    while j >= 0 {
                        want.push(32);
                        j -= 32;
                    }
                    let mut k = j + 24;
                    while k >= 0 {
                        want.push(8);
                        k -= 8;
                    }
                    let mut rem = k + 8;
                    if rem >= 4 {
                        want.push(4);
                        rem -= 4;
                    }
                    if rem >= 2 {
                        want.push(2);
                        rem -= 2;
                    }
                    if rem != 0 {
                        want.push(1);
                    }
                    want
                });
            }
        }
        assert_eq!(r630js_564869_model(0, &[]).1, Vec::<usize>::new());
        assert_eq!(r630js_564869_model(0, b"x").1, vec![1]);
        assert_eq!(r630js_564869_model(0, b"xy").1, vec![2]);
        assert_eq!(r630js_564869_model(0, b"xyz").1, vec![2, 1]);
        assert_eq!(r630js_564869_model(0, &[0u8; 4]).1, vec![4]);
        assert_eq!(r630js_564869_model(0, &[0u8; 8]).1, vec![8]);
        assert_eq!(r630js_564869_model(0, &[0u8; 128]).1, vec![128]);
        assert_eq!(r630js_564869_model(0, &[0u8; 129]).1, vec![128, 1]);
        assert_eq!(r630js_564869_model(0, &[0u8; 256]).1, vec![128, 128]);
        assert_eq!(
            r630js_564869_model(0, &[0u8; 255]).1,
            vec![128, 32, 32, 32, 8, 8, 8, 4, 2, 1]
        );
        assert_eq!(r630js_564869_model(3, &[0u8; 10]).1, vec![1, 4, 4, 1]);
        assert_eq!(r630js_564869_model(7, &[0u8; 7]).1, vec![1, 4, 2]);
        assert_eq!(r630js_564869_model(1, &[0u8; 2]).1, vec![1, 1]);
        assert_eq!(r630js_564869_model(6, &[0u8; 10]).1, vec![2, 8]);
    }

    #[test]
    fn r630js_5061f0_paint_labels() {
        assert_eq!(obs16("5061F0.5BE930"), [0xff51; 7]);
        assert_eq!(obs32("5061F0.5BE92E"), [0xFF51_0000; 7]);
        assert_eq!(
            (6u32.wrapping_sub(R630JS_5061F0_PRINTF_SUB) & 0xffff) as u16,
            0xff51
        );
        assert_eq!(R630JS_5061F0_PRINTF_ARG, 0x82);
        assert_eq!(obs8("5061F0.8287C0"), [8; 7]);
        assert_eq!(obs32("5061F0.8288C0"), [0; 7]);
        assert_eq!(obsstr("5061F0.59E08E"), b"but5");
        assert_eq!(obsstr("5061F0.59E093"), b"but4");
        let g5b926c = obs32("5061F0.5B926C");
        let g5b9256 = obs32("5061F0.5B9256");
        assert_eq!(g5b926c[5], 0x014F_0076);
        assert_eq!(g5b926c[5] >> 16, 335);
        assert_eq!(g5b9256[5] >> 16, 19);
        assert_eq!(g5b926c[0] >> 16, 90);
        assert_eq!(g5b9256[0] >> 16, 6);

        let obj = R630Js506Obj {
            w0a: 2 << 16,
            w0c: 3 << 16,
            w62: 4 << 16,
            w64: 5 << 16,
            w68: 0,
            w6c: 6 << 16,
            w6e: 7 << 16,
            w7c: 0,
        };
        let base = R630Js506In {
            obj,
            a3: 3,
            a2: 0xdead_beef,
            v4aa4c0_first: 6,
            v4aa4c0_second: 0x20,
            has_paint1: true,
            ec990: 1,
            c490430: 0,
            g8287c0: 8,
            w7c_word: 0,
            g8288c0: 0,
            has_paint2: true,
            g5b926c: g5b926c[0],
            g5b9256: g5b9256[0],
            v4aa380_g90: 7,
            ret534620: -2,
        };
        let mut ev = Vec::new();
        let out = r630js_5061f0_model(&base, &mut ev);
        assert_eq!(out.word_5be930, 0xff51);
        assert_eq!(out.label_ea, 0x59e08e);
        assert_eq!(out.ret, 0xdead_beef);
        assert_eq!(ev.len(), 5);
        assert_eq!(
            ev[0],
            R630Js506Event::FirstPaint {
                push: 0xff08_51c5,
                ecx: 0x10,
                ebx: -157,
                edx: 0x82,
                eax: 0xac
            }
        );
        assert_eq!(ev[1], R630Js506Event::LabelPicked(0x59e08e));
        assert_eq!(
            ev[2],
            R630Js506Event::TailArgs {
                ecx: 0x03ff_ffff,
                ebx: 6,
                edx: 7
            }
        );
        assert_eq!(ev[3], R630Js506Event::Call534620(0x59e08e));
        assert_eq!(ev[4], R630Js506Event::Call536110(0xffff_fffe));
        assert!(!ev
            .iter()
            .any(|e| matches!(e, R630Js506Event::SecondPaint { .. })));

        // 4AA050 false twice + 4EC990 false -> label B and global-derived tail args.
        let mut alt = base;
        alt.has_paint1 = false;
        alt.has_paint2 = false;
        alt.ec990 = 0;
        alt.g5b9256 = g5b9256[0];
        let mut ev = Vec::new();
        let out = r630js_5061f0_model(&alt, &mut ev);
        assert_eq!(out.label_ea, 0x59e093);
        assert_eq!(ev.len(), 4);
        assert_eq!(ev[0], R630Js506Event::LabelPicked(0x59e093));
        assert_eq!(
            ev[1],
            R630Js506Event::TailArgs {
                ecx: 0x07ff_ffff,
                ebx: 90,
                edx: 6 + 0x8c
            }
        );
        assert_eq!(ev[2], R630Js506Event::Call534620(0x59e093));
        assert_eq!(ev[3], R630Js506Event::Call536110(0xffff_fffe));

        // Label truth table: 4EC990 != 0 && 490430 == 0 && (byte_8287C0 & 1) == 0.
        for (ec990, c490430, g8287c0, want) in [
            (1u32, 0u32, 8u8, 0x59e08eu32),
            (0, 0, 8, 0x59e093),
            (1, 1, 8, 0x59e093),
            (1, 0, 9, 0x59e093),
            (1, 0, 10, 0x59e08e),
            (1, 0, 0xff, 0x59e093),
        ] {
            let mut c = base;
            c.has_paint1 = false;
            c.has_paint2 = false;
            c.ec990 = ec990;
            c.c490430 = c490430;
            c.g8287c0 = g8287c0;
            let mut ev = Vec::new();
            let out = r630js_5061f0_model(&c, &mut ev);
            assert_eq!(
                out.label_ea, want,
                "ec990 {} c490430 {} byte {}",
                ec990, c490430, g8287c0
            );
            assert!(ev.contains(&R630Js506Event::Call534620(want)));
        }

        // Second 537910 gate: word[a1+0x68] != 0 || word[dword[a1+0x7c]] != 0 || dword_8288C0 != 0.
        for (w68, w7c_word, g8288c0, want) in [
            (1u16, 0u16, 0u32, true),
            (0, 1, 0, true),
            (0, 0, 1, true),
            (0, 0, 0, false),
        ] {
            let mut c = base;
            c.has_paint1 = false;
            c.has_paint2 = false;
            c.obj.w68 = w68;
            c.w7c_word = w7c_word;
            c.g8288c0 = g8288c0;
            let mut ev = Vec::new();
            r630js_5061f0_model(&c, &mut ev);
            let found = ev.iter().any(|e| {
                *e == R630Js506Event::SecondPaint {
                    push: 0xe00f_0532,
                    eax: 2,
                    edx: 3,
                    ecx: 5,
                    ebx: 4,
                }
            });
            assert_eq!(
                found, want,
                "w68 {} w7c {} g8288c0 {}",
                w68, w7c_word, g8288c0
            );
        }

        // 534620 result is sign extended from AX (cwde) before 536110.
        let mut c = base;
        c.has_paint1 = false;
        c.has_paint2 = false;
        c.ret534620 = 0x1234_8000;
        let mut ev = Vec::new();
        r630js_5061f0_model(&c, &mut ev);
        assert!(ev.contains(&R630Js506Event::Call536110(0xffff_8000)));
    }

    #[test]
    fn r630js_55fca0_scan_state() {
        for label in [
            "55FCA0.9EECBC",
            "55FCA0.9EED08",
            "55FCA0.9EED10",
            "55FCA0.9EED0C",
            "55FCA0.9EED14",
            "55FCA0.9EECD8",
            "55FCA0.9EECC0",
            "55FCA0.9EECD4",
            "55FCA0.9EECB4",
            "55FCA0.9EECB8",
            "55FCA0.9EEC94",
        ] {
            assert_eq!(obs32(label), [0; 7], "{}", label);
        }
        assert_eq!(obs8("55FCA0.9EECA4"), [0; 7]);

        // Dump state is all zero.  With a1 != 0 the init copies it, making
        // f10 = -1; the forward scan (0 <= -1) is skipped and, with no backward
        // entry, the function returns 0 without touching the (null) arrays.
        let mut st = R630Js55State::default();
        let mut th = BTreeMap::new();
        let mut bytes = BTreeMap::new();
        let ret = r630js_55fca0_model(1, &mut st, &mut th, &mut bytes);
        assert_eq!(ret, 0);
        assert_eq!(
            st,
            R630Js55State {
                f10: -1,
                ..Default::default()
            }
        );
        assert!(th.is_empty());
        assert!(bytes.is_empty());

        // Forward fill from idx 0..=2 with thresholds 100: acc sequence 0,10,22
        // (step 10, +2 each slot); no commit because idx never exceeds old f08.
        let mut st = R630Js55State {
            color: 7,
            stride: 1,
            f14: 10,
            fd8: 0,
            ptr: 0x1000,
            fd4: 0x2000,
            f10: 2,
            ..Default::default()
        };
        let mut th: BTreeMap<u32, u32> = [(0x1000, 100), (0x1004, 100), (0x1008, 100)]
            .into_iter()
            .collect();
        let mut bytes = BTreeMap::new();
        let ret = r630js_55fca0_model(0, &mut st, &mut th, &mut bytes);
        assert_eq!(ret, 1);
        assert_eq!(th[&0x1000], 0);
        assert_eq!(th[&0x1004], 10);
        assert_eq!(th[&0x1008], 22);
        assert_eq!(bytes.get(&0x2000), Some(&7));
        assert_eq!(bytes.get(&0x2001), Some(&7));
        assert_eq!(bytes.get(&0x2002), Some(&7));
        assert_eq!(st.ptr, 0x1000);
        assert_eq!(st.fd4, 0x2000);
        assert_eq!(st.fd8, 0);
        assert_eq!(st.f08, 0);
        assert_eq!(st.f14, 10);
        // Second call skips all three filled slots and returns 0 unchanged.
        let before = st;
        let ret = r630js_55fca0_model(0, &mut st, &mut th, &mut bytes);
        assert_eq!(ret, 0);
        assert_eq!(st, before);
        assert_eq!(bytes.len(), 3);

        // Forward path with a commit (idx 2 > stored f08 1).
        let mut st = R630Js55State {
            color: 7,
            stride: 1,
            f08: 1,
            f10: 2,
            f0c: 1,
            f14: 10,
            fd8: 0,
            ptr: 0x1000,
            fd4: 0x2000,
            ..Default::default()
        };
        let mut th: BTreeMap<u32, u32> = [(0x1000, 0), (0x1004, 100), (0x1008, 100)]
            .into_iter()
            .collect();
        let mut bytes = BTreeMap::new();
        let ret = r630js_55fca0_model(0, &mut st, &mut th, &mut bytes);
        assert_eq!(ret, 1);
        assert_eq!(th[&0x1000], 0);
        assert_eq!(th[&0x1004], 10);
        assert_eq!(th[&0x1008], 100);
        assert_eq!(bytes.get(&0x2001), Some(&7));
        assert_eq!(st.f08, 2);
        assert_eq!(st.f14, 12);
        assert_eq!(st.fd8, 10);
        assert_eq!(st.ptr, 0x1004);
        assert_eq!(st.fd4, 0x2001);

        // Backward scan: forward is skipped (f08 2 > f10 1); at v8=0x1004
        // v11=52 < 100 commits and fills 0x1004=52, 0x1000=56, bytes at 0x200F/0x200E.
        let mut st = R630Js55State {
            color: 9,
            stride: 1,
            f08: 2,
            f10: 1,
            f0c: 0,
            f14: 0,
            fd8: 50,
            ptr: 0x1008,
            fd4: 0x2010,
            ..Default::default()
        };
        let mut th: BTreeMap<u32, u32> = [(0x1000, 100), (0x1004, 100)].into_iter().collect();
        let mut bytes = BTreeMap::new();
        let ret = r630js_55fca0_model(0, &mut st, &mut th, &mut bytes);
        assert_eq!(ret, 1);
        assert_eq!(th[&0x1004], 52);
        assert_eq!(th[&0x1000], 56);
        assert_eq!(bytes.get(&0x200f), Some(&9));
        assert_eq!(bytes.get(&0x200e), Some(&9));
        assert_eq!(bytes.len(), 2);
        assert_eq!(st.f08, 1);
        assert_eq!(st.f14, -2);
        assert_eq!(st.fd8, 52);
        assert_eq!(st.ptr, 0x1004);
        assert_eq!(st.fd4, 0x200f);
    }

    #[allow(clippy::too_many_arguments)]
    fn run_5752e0(
        a1: u32,
        g5c397c: u32,
        g5c78a0: u32,
        gate: u32,
        waits: &[R630Js575Wait],
        append_fail_at: Option<usize>,
        find_result: bool,
        tail_result: u32,
    ) -> R630Js575Out {
        let mut it = waits.iter().copied();
        let mut append_idx = 0usize;
        let mut append = |_a1: u32, _n: u32, _src: u32, gate: &mut u32| {
            if append_fail_at == Some(append_idx) {
                *gate = 1;
            }
            append_idx += 1;
        };
        let mut mark = |_a1: u32| {};
        r630js_5752e0_model(
            a1,
            g5c397c,
            g5c78a0,
            gate,
            &mut it,
            &mut append,
            &mut mark,
            find_result,
            tail_result,
        )
    }

    #[test]
    fn r630js_5752e0_ate_stream() {
        assert_eq!(obs32("5752E0.5C78A0"), [0; 7]);
        assert_eq!(obs32("5752E0.5C39FC"), [0; 7]);
        assert_eq!(obs32("5752E0.5C397C"), [0x80; 7]);
        assert_eq!(obs32("5752E0.5C78A4"), [0x005A_ACB0; 7]);
        assert_eq!(obsstr("5752E0.5AACB0"), b"ATE1\r");
        assert_eq!(obsstr("5752E0.5AAEE4"), b"+++");
        assert_eq!(obsstr("5752E0.5AAEE8"), b"AT");
        assert_eq!(R630JS_5752E0_PLUS_LEN, 3);
        assert_eq!(R630JS_5752E0_ATE_LEN, 5);
        assert_eq!(3 * 0x80 / 2, 192);
        assert_eq!(0x80 / 4, 32);

        let ok = R630Js575Wait {
            main_thread: true,
            fail: false,
        };
        let ok2 = R630Js575Wait {
            main_thread: false,
            fail: false,
        };
        let out = run_5752e0(0x1111, 0x80, 0, 0, &[ok, ok2, ok], None, true, 0);
        assert!(out.ret);
        assert_eq!(out.gate, 0);
        assert_eq!(out.g5c78a0, 32);
        assert_eq!(
            out.steps,
            vec![
                R630Js575Step::Wait {
                    n: 192,
                    main_thread: true
                },
                R630Js575Step::Append {
                    n: 3,
                    src: 0x5AAEE4
                },
                R630Js575Step::Wait {
                    n: 192,
                    main_thread: false
                },
                R630Js575Step::Append {
                    n: 5,
                    src: 0x5AACB0
                },
                R630Js575Step::Wait {
                    n: 32,
                    main_thread: true
                },
                R630Js575Step::Mark,
                R630Js575Step::Find {
                    str_ea: 0x5AAEE8,
                    flag: 0
                },
                R630Js575Step::Tail { n: 256 },
            ]
        );
        // Preset 5C78A0 is not recomputed when nonzero.
        let out = run_5752e0(1, 0x80, 99, 0, &[ok, ok2, ok], None, true, 0);
        assert_eq!(out.g5c78a0, 99);
        assert_eq!(
            out.steps[4],
            R630Js575Step::Wait {
                n: 99,
                main_thread: true
            }
        );

        // Failure at each of the three waits sets the sticky gate and stops.
        let bad = R630Js575Wait {
            main_thread: true,
            fail: true,
        };
        let out = run_5752e0(0, 0x80, 0, 0, &[bad], None, true, 0);
        assert!(!out.ret);
        assert_eq!(out.gate, 1);
        assert_eq!(out.g5c78a0, 32);
        assert_eq!(
            out.steps,
            vec![R630Js575Step::Wait {
                n: 192,
                main_thread: true
            }]
        );
        let out = run_5752e0(0, 0x80, 0, 0, &[ok, bad], None, true, 0);
        assert_eq!(out.gate, 1);
        assert_eq!(out.steps.len(), 3);
        assert_eq!(
            out.steps[2],
            R630Js575Step::Wait {
                n: 192,
                main_thread: true
            }
        );
        let out = run_5752e0(0, 0x80, 0, 0, &[ok, ok2, bad], None, true, 0);
        assert_eq!(out.gate, 1);
        assert_eq!(out.steps.len(), 5);
        assert_eq!(
            out.steps[4],
            R630Js575Step::Wait {
                n: 32,
                main_thread: true
            }
        );
        // 575F00 itself can set the gate; the code rechecks it after each append.
        let out = run_5752e0(0, 0x80, 0, 0, &[ok, ok2], Some(0), true, 0);
        assert!(!out.ret);
        assert_eq!(out.gate, 1);
        assert_eq!(out.steps.len(), 2);
        let out = run_5752e0(0, 0x80, 0, 0, &[ok, ok2], Some(1), true, 0);
        assert_eq!(out.gate, 1);
        assert_eq!(out.steps.len(), 4);
        // Pre-set gate: 5C78A0 is still derived, then the function returns false immediately.
        let out = run_5752e0(0, 0x80, 0, 1, &[], None, true, 0);
        assert!(!out.ret);
        assert_eq!(out.gate, 1);
        assert_eq!(out.g5c78a0, 32);
        assert!(out.steps.is_empty());
        // 5751A0 false -> return false without calling 574EE0; tail != 0 -> false.
        let out = run_5752e0(0, 0x80, 0, 0, &[ok, ok2, ok], None, false, 0);
        assert!(!out.ret);
        assert_eq!(out.gate, 0);
        assert_eq!(
            out.steps.last(),
            Some(&R630Js575Step::Find {
                str_ea: 0x5AAEE8,
                flag: 0
            })
        );
        let out = run_5752e0(0, 0x80, 0, 0, &[ok, ok2, ok], None, true, 1);
        assert!(!out.ret);
        assert_eq!(out.gate, 0);
        assert_eq!(out.steps.last(), Some(&R630Js575Step::Tail { n: 256 }));
    }

    #[test]
    fn r630js_46d4a0_init_fastpath() {
        let g43c = obs32("46D4A0.68943C");
        let g440 = obs32("46D4A0.689440");
        let g518 = obs32("46D4A0.689518");
        let g524 = obs32("46D4A0.689524");
        assert_eq!(obs32("46D4A0.689520"), [0; 7]);
        assert_eq!(obs32("46D4A0.689528"), [0; 7]);
        assert_eq!(obs32("46D4A0.68951C"), [0; 7]);
        assert_eq!(g518, [0, 0, 0, 0, 0, 1, 0]);
        assert_eq!(g524, [0xbb4, 0xb18, 0xb18, 0xb18, 0xb18, 0xae0, 0xae8]);
        assert_eq!(obs32("46D4A0.589A00"), [24; 7]);
        assert_eq!(obs32("46D4A0.58F4C8")[0], 0x761A_31A0);
        assert_eq!(obs32("46D4A0.58F804")[0], 0x7648_1AD0);
        assert_eq!(R630JS_46D4A0_DI_VERB, 5);
        assert_eq!(R630JS_46D4A0_EVENT_W, 640);
        assert_eq!(R630JS_46D4A0_EVENT_H, 480);
        assert_eq!(R630JS_46D4A0_BIFF, (0x14, 0x10, 0, 0, 0x20));

        let inputs = R630Js46Inputs::default();
        for d in 0..7 {
            assert!(g43c[d] != 0 && g440[d] != 0, "dump {}", d);
            let mut st = R630Js46State {
                g43c: g43c[d],
                g440: g440[d],
                g520: obs32("46D4A0.689520")[d],
                g524: g524[d],
                g528: obs32("46D4A0.689528")[d],
                g518: g518[d],
                g51c: obs32("46D4A0.68951C")[d],
            };
            let (ret, ev) = r630js_46d4a0_model(&inputs, &mut st);
            assert_eq!(ret, 1, "dump {}", d);
            assert_eq!(
                ev,
                vec![R630Js46Event::Call46F020, R630Js46Event::Call46D6E0]
            );
            assert_eq!(st.g518, 0);
            assert_eq!(st.g51c, 0);
            assert_eq!(st.g43c, g43c[d]);
            assert_eq!(st.g440, g440[d]);
            assert_eq!(st.g520, 0);
        }

        // 46D2F0 leaves 68943C zero -> return 0.
        let mut st = R630Js46State::default();
        let (ret, ev) = r630js_46d4a0_model(&R630Js46Inputs::default(), &mut st);
        assert_eq!(ret, 0);
        assert_eq!(ev, vec![R630Js46Event::Call46D2F0]);
        assert_eq!(st, R630Js46State::default());

        let ok = R630Js46Inputs {
            d2f0_sets_g43c: true,
            swap_mouse_true: true,
            create_event_ok: true,
            ..Default::default()
        };
        let mut st = R630Js46State::default();
        let (ret, ev) = r630js_46d4a0_model(&ok, &mut st);
        assert_eq!(ret, 1);
        assert_eq!(
            ev,
            vec![
                R630Js46Event::Call46D2F0,
                R630Js46Event::SwapMouse(true),
                R630Js46Event::CoopCreate,
                R630Js46Event::SetDataFormat,
                R630Js46Event::Call46EF20,
                R630Js46Event::CreateEventA,
                R630Js46Event::SetEvent,
                R630Js46Event::SetCoopLevel,
                R630Js46Event::Alloc32,
                R630Js46Event::RegisterHandler,
                R630Js46Event::Call46F020,
                R630Js46Event::Call46D6E0,
            ]
        );
        assert_eq!(st.g520, 1);
        assert_eq!(st.g524, 1);
        assert_eq!(st.g528, 1);
        assert_eq!(st.g518, 0);
        assert_eq!(st.g51c, 0);

        // SwapMouseButton(1) false -> record 0 and call SwapMouseButton(0).
        let mut no_swap = ok;
        no_swap.swap_mouse_true = false;
        let mut st = R630Js46State::default();
        let (ret, ev) = r630js_46d4a0_model(&no_swap, &mut st);
        assert_eq!(ret, 1);
        assert!(ev.contains(&R630Js46Event::SwapMouse(true)));
        assert!(ev.contains(&R630Js46Event::SwapMouse(false)));
        assert_eq!(st.g520, 0);
        assert_eq!(st.g524, 1);

        // Failure stages: each returns 0, stops at the failing call, leaves 689440=0 until
        // coop creation succeeds.
        let stages: [(R630Js46Inputs, R630Js46Event); 6] = [
            (
                R630Js46Inputs {
                    coop_create_error: true,
                    ..ok
                },
                R630Js46Event::CoopCreate,
            ),
            (
                R630Js46Inputs {
                    set_format_error: true,
                    ..ok
                },
                R630Js46Event::SetDataFormat,
            ),
            (
                R630Js46Inputs {
                    ef20_zero: true,
                    ..ok
                },
                R630Js46Event::Call46EF20,
            ),
            (
                R630Js46Inputs {
                    create_event_ok: false,
                    ..ok
                },
                R630Js46Event::CreateEventA,
            ),
            (
                R630Js46Inputs {
                    set_event_error: true,
                    ..ok
                },
                R630Js46Event::SetEvent,
            ),
            (
                R630Js46Inputs {
                    set_coop_error: true,
                    ..ok
                },
                R630Js46Event::SetCoopLevel,
            ),
        ];
        for (inp, last) in stages {
            let mut st = R630Js46State::default();
            let (ret, ev) = r630js_46d4a0_model(&inp, &mut st);
            assert_eq!(ret, 0, "fail at {:?}", last);
            assert_eq!(ev.last(), Some(&last), "fail at {:?}", last);
            assert_eq!(ev[0], R630Js46Event::Call46D2F0);
            assert_eq!(st.g518, 0);
            assert_eq!(st.g51c, 0);
            assert_eq!(st.g528, 0);
        }
    }
}
