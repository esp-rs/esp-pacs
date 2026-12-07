#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - need_des"]
    #[inline(always)]
    pub const fn approach_work_meas_num(self) -> APPROACH_WORK_MEAS_NUM {
        unsafe { <APPROACH_WORK_MEAS_NUM>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn scan_ctrl1(self) -> SCAN_CTRL1 {
        unsafe { <SCAN_CTRL1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn scan_ctrl2(self) -> SCAN_CTRL2 {
        unsafe { <SCAN_CTRL2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn work(self) -> WORK {
        unsafe { <WORK>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn work_meas_num(self) -> WORK_MEAS_NUM {
        unsafe { <WORK_MEAS_NUM>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn filter1(self) -> FILTER1 {
        unsafe { <FILTER1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn filter2(self) -> FILTER2 {
        unsafe { <FILTER2>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn filter3(self) -> FILTER3 {
        unsafe { <FILTER3>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn slp0(self) -> SLP0 {
        unsafe { <SLP0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn slp1(self) -> SLP1 {
        unsafe { <SLP1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn clr(self) -> CLR {
        unsafe { <CLR>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn approach(self) -> APPROACH {
        unsafe { <APPROACH>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn freq0_scan_para(self) -> FREQ0_SCAN_PARA {
        unsafe { <FREQ0_SCAN_PARA>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn freq1_scan_para(self) -> FREQ1_SCAN_PARA {
        unsafe { <FREQ1_SCAN_PARA>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn freq2_scan_para(self) -> FREQ2_SCAN_PARA {
        unsafe { <FREQ2_SCAN_PARA>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn ana_para(self) -> ANA_PARA {
        unsafe { <ANA_PARA>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - need_des"]
    #[inline(always)]
    pub const fn mux0(self) -> MUX0 {
        unsafe { <MUX0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - need_des"]
    #[inline(always)]
    pub const fn mux1(self) -> MUX1 {
        unsafe { <MUX1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - need_des"]
    #[inline(always)]
    pub const fn pad0_th0(self) -> PAD0_TH0 {
        unsafe { <PAD0_TH0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - need_des"]
    #[inline(always)]
    pub const fn pad0_th1(self) -> PAD0_TH1 {
        unsafe { <PAD0_TH1>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - need_des"]
    #[inline(always)]
    pub const fn pad0_th2(self) -> PAD0_TH2 {
        unsafe { <PAD0_TH2>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - need_des"]
    #[inline(always)]
    pub const fn pad1_th0(self) -> PAD1_TH0 {
        unsafe { <PAD1_TH0>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - need_des"]
    #[inline(always)]
    pub const fn pad1_th1(self) -> PAD1_TH1 {
        unsafe { <PAD1_TH1>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - need_des"]
    #[inline(always)]
    pub const fn pad1_th2(self) -> PAD1_TH2 {
        unsafe { <PAD1_TH2>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - need_des"]
    #[inline(always)]
    pub const fn pad2_th0(self) -> PAD2_TH0 {
        unsafe { <PAD2_TH0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - need_des"]
    #[inline(always)]
    pub const fn pad2_th1(self) -> PAD2_TH1 {
        unsafe { <PAD2_TH1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - need_des"]
    #[inline(always)]
    pub const fn pad2_th2(self) -> PAD2_TH2 {
        unsafe { <PAD2_TH2>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - need_des"]
    #[inline(always)]
    pub const fn pad3_th0(self) -> PAD3_TH0 {
        unsafe { <PAD3_TH0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - need_des"]
    #[inline(always)]
    pub const fn pad3_th1(self) -> PAD3_TH1 {
        unsafe { <PAD3_TH1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - need_des"]
    #[inline(always)]
    pub const fn pad3_th2(self) -> PAD3_TH2 {
        unsafe { <PAD3_TH2>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - need_des"]
    #[inline(always)]
    pub const fn pad4_th0(self) -> PAD4_TH0 {
        unsafe { <PAD4_TH0>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - need_des"]
    #[inline(always)]
    pub const fn pad4_th1(self) -> PAD4_TH1 {
        unsafe { <PAD4_TH1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - need_des"]
    #[inline(always)]
    pub const fn pad4_th2(self) -> PAD4_TH2 {
        unsafe { <PAD4_TH2>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - need_des"]
    #[inline(always)]
    pub const fn pad5_th0(self) -> PAD5_TH0 {
        unsafe { <PAD5_TH0>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - need_des"]
    #[inline(always)]
    pub const fn pad5_th1(self) -> PAD5_TH1 {
        unsafe { <PAD5_TH1>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - need_des"]
    #[inline(always)]
    pub const fn pad5_th2(self) -> PAD5_TH2 {
        unsafe { <PAD5_TH2>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - need_des"]
    #[inline(always)]
    pub const fn pad6_th0(self) -> PAD6_TH0 {
        unsafe { <PAD6_TH0>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - need_des"]
    #[inline(always)]
    pub const fn pad6_th1(self) -> PAD6_TH1 {
        unsafe { <PAD6_TH1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - need_des"]
    #[inline(always)]
    pub const fn pad6_th2(self) -> PAD6_TH2 {
        unsafe { <PAD6_TH2>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - need_des"]
    #[inline(always)]
    pub const fn pad7_th0(self) -> PAD7_TH0 {
        unsafe { <PAD7_TH0>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - need_des"]
    #[inline(always)]
    pub const fn pad7_th1(self) -> PAD7_TH1 {
        unsafe { <PAD7_TH1>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - need_des"]
    #[inline(always)]
    pub const fn pad7_th2(self) -> PAD7_TH2 {
        unsafe { <PAD7_TH2>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - need_des"]
    #[inline(always)]
    pub const fn pad8_th0(self) -> PAD8_TH0 {
        unsafe { <PAD8_TH0>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - need_des"]
    #[inline(always)]
    pub const fn pad8_th1(self) -> PAD8_TH1 {
        unsafe { <PAD8_TH1>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - need_des"]
    #[inline(always)]
    pub const fn pad8_th2(self) -> PAD8_TH2 {
        unsafe { <PAD8_TH2>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - need_des"]
    #[inline(always)]
    pub const fn pad9_th0(self) -> PAD9_TH0 {
        unsafe { <PAD9_TH0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - need_des"]
    #[inline(always)]
    pub const fn pad9_th1(self) -> PAD9_TH1 {
        unsafe { <PAD9_TH1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - need_des"]
    #[inline(always)]
    pub const fn pad9_th2(self) -> PAD9_TH2 {
        unsafe { <PAD9_TH2>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - need_des"]
    #[inline(always)]
    pub const fn pad10_th0(self) -> PAD10_TH0 {
        unsafe { <PAD10_TH0>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - need_des"]
    #[inline(always)]
    pub const fn pad10_th1(self) -> PAD10_TH1 {
        unsafe { <PAD10_TH1>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - need_des"]
    #[inline(always)]
    pub const fn pad10_th2(self) -> PAD10_TH2 {
        unsafe { <PAD10_TH2>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - need_des"]
    #[inline(always)]
    pub const fn pad11_th0(self) -> PAD11_TH0 {
        unsafe { <PAD11_TH0>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - need_des"]
    #[inline(always)]
    pub const fn pad11_th1(self) -> PAD11_TH1 {
        unsafe { <PAD11_TH1>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - need_des"]
    #[inline(always)]
    pub const fn pad11_th2(self) -> PAD11_TH2 {
        unsafe { <PAD11_TH2>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - need_des"]
    #[inline(always)]
    pub const fn pad12_th0(self) -> PAD12_TH0 {
        unsafe { <PAD12_TH0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - need_des"]
    #[inline(always)]
    pub const fn pad12_th1(self) -> PAD12_TH1 {
        unsafe { <PAD12_TH1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - need_des"]
    #[inline(always)]
    pub const fn pad12_th2(self) -> PAD12_TH2 {
        unsafe { <PAD12_TH2>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - need_des"]
    #[inline(always)]
    pub const fn pad13_th0(self) -> PAD13_TH0 {
        unsafe { <PAD13_TH0>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - need_des"]
    #[inline(always)]
    pub const fn pad13_th1(self) -> PAD13_TH1 {
        unsafe { <PAD13_TH1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - need_des"]
    #[inline(always)]
    pub const fn pad13_th2(self) -> PAD13_TH2 {
        unsafe { <PAD13_TH2>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - need_des"]
    #[inline(always)]
    pub const fn pad14_th0(self) -> PAD14_TH0 {
        unsafe { <PAD14_TH0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - need_des"]
    #[inline(always)]
    pub const fn pad14_th1(self) -> PAD14_TH1 {
        unsafe { <PAD14_TH1>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - need_des"]
    #[inline(always)]
    pub const fn pad14_th2(self) -> PAD14_TH2 {
        unsafe { <PAD14_TH2>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x0641_9064`. Fields: [`R`](approach_work_meas_num::R), [`W`](approach_work_meas_num::W)."]
pub type APPROACH_WORK_MEAS_NUM = crate::Reg<approach_work_meas_num::APPROACH_WORK_MEAS_NUM_SPEC>;
#[doc = "need_des"]
pub mod approach_work_meas_num;
#[doc = "need_des\n\nRead-write, reset value `0x0008_0000`. Fields: [`R`](scan_ctrl1::R), [`W`](scan_ctrl1::W)."]
pub type SCAN_CTRL1 = crate::Reg<scan_ctrl1::SCAN_CTRL1_SPEC>;
#[doc = "need_des"]
pub mod scan_ctrl1;
#[doc = "need_des\n\nRead-write, reset value `0x37bf_ffc1`. Fields: [`R`](scan_ctrl2::R), [`W`](scan_ctrl2::W)."]
pub type SCAN_CTRL2 = crate::Reg<scan_ctrl2::SCAN_CTRL2_SPEC>;
#[doc = "need_des"]
pub mod scan_ctrl2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](work::R), [`W`](work::W)."]
pub type WORK = crate::Reg<work::WORK_SPEC>;
#[doc = "need_des"]
pub mod work;
#[doc = "need_des\n\nRead-write, reset value `0x0641_9064`. Fields: [`R`](work_meas_num::R), [`W`](work_meas_num::W)."]
pub type WORK_MEAS_NUM = crate::Reg<work_meas_num::WORK_MEAS_NUM_SPEC>;
#[doc = "need_des"]
pub mod work_meas_num;
#[doc = "need_des\n\nRead-write, reset value `0x6a0a_0200`. Fields: [`R`](filter1::R), [`W`](filter1::W)."]
pub type FILTER1 = crate::Reg<filter1::FILTER1_SPEC>;
#[doc = "need_des"]
pub mod filter1;
#[doc = "need_des\n\nRead-write, reset value `0x1fff_8000`. Fields: [`R`](filter2::R), [`W`](filter2::W)."]
pub type FILTER2 = crate::Reg<filter2::FILTER2_SPEC>;
#[doc = "need_des"]
pub mod filter2;
#[doc = "need_des\n\nRead-write, reset value `0x007e_0000`. Fields: [`R`](filter3::R), [`W`](filter3::W)."]
pub type FILTER3 = crate::Reg<filter3::FILTER3_SPEC>;
#[doc = "need_des"]
pub mod filter3;
#[doc = "need_des\n\nRead-write, reset value `0x001e_0000`. Fields: [`R`](slp0::R), [`W`](slp0::W)."]
pub type SLP0 = crate::Reg<slp0::SLP0_SPEC>;
#[doc = "need_des"]
pub mod slp0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](slp1::R), [`W`](slp1::W)."]
pub type SLP1 = crate::Reg<slp1::SLP1_SPEC>;
#[doc = "need_des"]
pub mod slp1;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](clr::W)."]
pub type CLR = crate::Reg<clr::CLR_SPEC>;
#[doc = "need_des"]
pub mod clr;
#[doc = "need_des\n\nRead-write, reset value `0x0fff`. Fields: [`R`](approach::R), [`W`](approach::W)."]
pub type APPROACH = crate::Reg<approach::APPROACH_SPEC>;
#[doc = "need_des"]
pub mod approach;
#[doc = "need_des\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](freq0_scan_para::R), [`W`](freq0_scan_para::W)."]
pub type FREQ0_SCAN_PARA = crate::Reg<freq0_scan_para::FREQ0_SCAN_PARA_SPEC>;
#[doc = "need_des"]
pub mod freq0_scan_para;
#[doc = "need_des\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](freq1_scan_para::R), [`W`](freq1_scan_para::W)."]
pub type FREQ1_SCAN_PARA = crate::Reg<freq1_scan_para::FREQ1_SCAN_PARA_SPEC>;
#[doc = "need_des"]
pub mod freq1_scan_para;
#[doc = "need_des\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](freq2_scan_para::R), [`W`](freq2_scan_para::W)."]
pub type FREQ2_SCAN_PARA = crate::Reg<freq2_scan_para::FREQ2_SCAN_PARA_SPEC>;
#[doc = "need_des"]
pub mod freq2_scan_para;
#[doc = "need_des\n\nRead-write, reset value `0x1800`. Fields: [`R`](ana_para::R), [`W`](ana_para::W)."]
pub type ANA_PARA = crate::Reg<ana_para::ANA_PARA_SPEC>;
#[doc = "need_des"]
pub mod ana_para;
#[doc = "need_des\n\nRead-write, reset value `0x2000_0000`. Fields: [`R`](mux0::R), [`W`](mux0::W)."]
pub type MUX0 = crate::Reg<mux0::MUX0_SPEC>;
#[doc = "need_des"]
pub mod mux0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](mux1::R), [`W`](mux1::W)."]
pub type MUX1 = crate::Reg<mux1::MUX1_SPEC>;
#[doc = "need_des"]
pub mod mux1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad0_th0::R), [`W`](pad0_th0::W)."]
pub type PAD0_TH0 = crate::Reg<pad0_th0::PAD0_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad0_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad0_th1::R), [`W`](pad0_th1::W)."]
pub type PAD0_TH1 = crate::Reg<pad0_th1::PAD0_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad0_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad0_th2::R), [`W`](pad0_th2::W)."]
pub type PAD0_TH2 = crate::Reg<pad0_th2::PAD0_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad0_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad1_th0::R), [`W`](pad1_th0::W)."]
pub type PAD1_TH0 = crate::Reg<pad1_th0::PAD1_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad1_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad1_th1::R), [`W`](pad1_th1::W)."]
pub type PAD1_TH1 = crate::Reg<pad1_th1::PAD1_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad1_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad1_th2::R), [`W`](pad1_th2::W)."]
pub type PAD1_TH2 = crate::Reg<pad1_th2::PAD1_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad1_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad2_th0::R), [`W`](pad2_th0::W)."]
pub type PAD2_TH0 = crate::Reg<pad2_th0::PAD2_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad2_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad2_th1::R), [`W`](pad2_th1::W)."]
pub type PAD2_TH1 = crate::Reg<pad2_th1::PAD2_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad2_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad2_th2::R), [`W`](pad2_th2::W)."]
pub type PAD2_TH2 = crate::Reg<pad2_th2::PAD2_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad2_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad3_th0::R), [`W`](pad3_th0::W)."]
pub type PAD3_TH0 = crate::Reg<pad3_th0::PAD3_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad3_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad3_th1::R), [`W`](pad3_th1::W)."]
pub type PAD3_TH1 = crate::Reg<pad3_th1::PAD3_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad3_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad3_th2::R), [`W`](pad3_th2::W)."]
pub type PAD3_TH2 = crate::Reg<pad3_th2::PAD3_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad3_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad4_th0::R), [`W`](pad4_th0::W)."]
pub type PAD4_TH0 = crate::Reg<pad4_th0::PAD4_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad4_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad4_th1::R), [`W`](pad4_th1::W)."]
pub type PAD4_TH1 = crate::Reg<pad4_th1::PAD4_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad4_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad4_th2::R), [`W`](pad4_th2::W)."]
pub type PAD4_TH2 = crate::Reg<pad4_th2::PAD4_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad4_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad5_th0::R), [`W`](pad5_th0::W)."]
pub type PAD5_TH0 = crate::Reg<pad5_th0::PAD5_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad5_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad5_th1::R), [`W`](pad5_th1::W)."]
pub type PAD5_TH1 = crate::Reg<pad5_th1::PAD5_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad5_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad5_th2::R), [`W`](pad5_th2::W)."]
pub type PAD5_TH2 = crate::Reg<pad5_th2::PAD5_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad5_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad6_th0::R), [`W`](pad6_th0::W)."]
pub type PAD6_TH0 = crate::Reg<pad6_th0::PAD6_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad6_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad6_th1::R), [`W`](pad6_th1::W)."]
pub type PAD6_TH1 = crate::Reg<pad6_th1::PAD6_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad6_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad6_th2::R), [`W`](pad6_th2::W)."]
pub type PAD6_TH2 = crate::Reg<pad6_th2::PAD6_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad6_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad7_th0::R), [`W`](pad7_th0::W)."]
pub type PAD7_TH0 = crate::Reg<pad7_th0::PAD7_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad7_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad7_th1::R), [`W`](pad7_th1::W)."]
pub type PAD7_TH1 = crate::Reg<pad7_th1::PAD7_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad7_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad7_th2::R), [`W`](pad7_th2::W)."]
pub type PAD7_TH2 = crate::Reg<pad7_th2::PAD7_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad7_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad8_th0::R), [`W`](pad8_th0::W)."]
pub type PAD8_TH0 = crate::Reg<pad8_th0::PAD8_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad8_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad8_th1::R), [`W`](pad8_th1::W)."]
pub type PAD8_TH1 = crate::Reg<pad8_th1::PAD8_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad8_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad8_th2::R), [`W`](pad8_th2::W)."]
pub type PAD8_TH2 = crate::Reg<pad8_th2::PAD8_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad8_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad9_th0::R), [`W`](pad9_th0::W)."]
pub type PAD9_TH0 = crate::Reg<pad9_th0::PAD9_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad9_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad9_th1::R), [`W`](pad9_th1::W)."]
pub type PAD9_TH1 = crate::Reg<pad9_th1::PAD9_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad9_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad9_th2::R), [`W`](pad9_th2::W)."]
pub type PAD9_TH2 = crate::Reg<pad9_th2::PAD9_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad9_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad10_th0::R), [`W`](pad10_th0::W)."]
pub type PAD10_TH0 = crate::Reg<pad10_th0::PAD10_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad10_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad10_th1::R), [`W`](pad10_th1::W)."]
pub type PAD10_TH1 = crate::Reg<pad10_th1::PAD10_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad10_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad10_th2::R), [`W`](pad10_th2::W)."]
pub type PAD10_TH2 = crate::Reg<pad10_th2::PAD10_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad10_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad11_th0::R), [`W`](pad11_th0::W)."]
pub type PAD11_TH0 = crate::Reg<pad11_th0::PAD11_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad11_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad11_th1::R), [`W`](pad11_th1::W)."]
pub type PAD11_TH1 = crate::Reg<pad11_th1::PAD11_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad11_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad11_th2::R), [`W`](pad11_th2::W)."]
pub type PAD11_TH2 = crate::Reg<pad11_th2::PAD11_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad11_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad12_th0::R), [`W`](pad12_th0::W)."]
pub type PAD12_TH0 = crate::Reg<pad12_th0::PAD12_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad12_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad12_th1::R), [`W`](pad12_th1::W)."]
pub type PAD12_TH1 = crate::Reg<pad12_th1::PAD12_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad12_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad12_th2::R), [`W`](pad12_th2::W)."]
pub type PAD12_TH2 = crate::Reg<pad12_th2::PAD12_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad12_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad13_th0::R), [`W`](pad13_th0::W)."]
pub type PAD13_TH0 = crate::Reg<pad13_th0::PAD13_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad13_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad13_th1::R), [`W`](pad13_th1::W)."]
pub type PAD13_TH1 = crate::Reg<pad13_th1::PAD13_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad13_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad13_th2::R), [`W`](pad13_th2::W)."]
pub type PAD13_TH2 = crate::Reg<pad13_th2::PAD13_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad13_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad14_th0::R), [`W`](pad14_th0::W)."]
pub type PAD14_TH0 = crate::Reg<pad14_th0::PAD14_TH0_SPEC>;
#[doc = "need_des"]
pub mod pad14_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad14_th1::R), [`W`](pad14_th1::W)."]
pub type PAD14_TH1 = crate::Reg<pad14_th1::PAD14_TH1_SPEC>;
#[doc = "need_des"]
pub mod pad14_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pad14_th2::R), [`W`](pad14_th2::W)."]
pub type PAD14_TH2 = crate::Reg<pad14_th2::PAD14_TH2_SPEC>;
#[doc = "need_des"]
pub mod pad14_th2;
#[doc = "need_des\n\nRead-write, reset value `0x0250_8140`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
