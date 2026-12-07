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
    pub const fn bod_mode0_cntl(self) -> BOD_MODE0_CNTL {
        unsafe { <BOD_MODE0_CNTL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - need_des"]
    #[inline(always)]
    pub const fn bod_mode1_cntl(self) -> BOD_MODE1_CNTL {
        unsafe { <BOD_MODE1_CNTL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - need_des"]
    #[inline(always)]
    pub const fn vdd_source_cntl(self) -> VDD_SOURCE_CNTL {
        unsafe { <VDD_SOURCE_CNTL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - need_des"]
    #[inline(always)]
    pub const fn vddbat_bod_cntl(self) -> VDDBAT_BOD_CNTL {
        unsafe { <VDDBAT_BOD_CNTL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - need_des"]
    #[inline(always)]
    pub const fn vddbat_charge_cntl(self) -> VDDBAT_CHARGE_CNTL {
        unsafe { <VDDBAT_CHARGE_CNTL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn ck_glitch_cntl(self) -> CK_GLITCH_CNTL {
        unsafe { <CK_GLITCH_CNTL>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn pg_glitch_cntl(self) -> PG_GLITCH_CNTL {
        unsafe { <PG_GLITCH_CNTL>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn fib_enable(self) -> FIB_ENABLE {
        unsafe { <FIB_ENABLE>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn lp_int_raw(self) -> LP_INT_RAW {
        unsafe { <LP_INT_RAW>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn lp_int_st(self) -> LP_INT_ST {
        unsafe { <LP_INT_ST>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn lp_int_ena(self) -> LP_INT_ENA {
        unsafe { <LP_INT_ENA>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn lp_int_clr(self) -> LP_INT_CLR {
        unsafe { <LP_INT_CLR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0xfc - need_des"]
    #[inline(always)]
    pub const fn touch_approach_work_meas_num(self) -> TOUCH_APPROACH_WORK_MEAS_NUM {
        unsafe { <TOUCH_APPROACH_WORK_MEAS_NUM>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - need_des"]
    #[inline(always)]
    pub const fn touch_scan_ctrl1(self) -> TOUCH_SCAN_CTRL1 {
        unsafe { <TOUCH_SCAN_CTRL1>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - need_des"]
    #[inline(always)]
    pub const fn touch_scan_ctrl2(self) -> TOUCH_SCAN_CTRL2 {
        unsafe { <TOUCH_SCAN_CTRL2>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - need_des"]
    #[inline(always)]
    pub const fn touch_work(self) -> TOUCH_WORK {
        unsafe { <TOUCH_WORK>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - need_des"]
    #[inline(always)]
    pub const fn touch_work_meas_num(self) -> TOUCH_WORK_MEAS_NUM {
        unsafe { <TOUCH_WORK_MEAS_NUM>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - need_des"]
    #[inline(always)]
    pub const fn touch_filter1(self) -> TOUCH_FILTER1 {
        unsafe { <TOUCH_FILTER1>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - need_des"]
    #[inline(always)]
    pub const fn touch_filter2(self) -> TOUCH_FILTER2 {
        unsafe { <TOUCH_FILTER2>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - need_des"]
    #[inline(always)]
    pub const fn touch_filter3(self) -> TOUCH_FILTER3 {
        unsafe { <TOUCH_FILTER3>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - need_des"]
    #[inline(always)]
    pub const fn touch_slp0(self) -> TOUCH_SLP0 {
        unsafe { <TOUCH_SLP0>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - need_des"]
    #[inline(always)]
    pub const fn touch_slp1(self) -> TOUCH_SLP1 {
        unsafe { <TOUCH_SLP1>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - need_des"]
    #[inline(always)]
    pub const fn touch_clr(self) -> TOUCH_CLR {
        unsafe { <TOUCH_CLR>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - need_des"]
    #[inline(always)]
    pub const fn touch_approach(self) -> TOUCH_APPROACH {
        unsafe { <TOUCH_APPROACH>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - need_des"]
    #[inline(always)]
    pub const fn touch_freq0_scan_para(self) -> TOUCH_FREQ0_SCAN_PARA {
        unsafe { <TOUCH_FREQ0_SCAN_PARA>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - need_des"]
    #[inline(always)]
    pub const fn touch_freq1_scan_para(self) -> TOUCH_FREQ1_SCAN_PARA {
        unsafe { <TOUCH_FREQ1_SCAN_PARA>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - need_des"]
    #[inline(always)]
    pub const fn touch_freq2_scan_para(self) -> TOUCH_FREQ2_SCAN_PARA {
        unsafe { <TOUCH_FREQ2_SCAN_PARA>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - need_des"]
    #[inline(always)]
    pub const fn touch_ana_para(self) -> TOUCH_ANA_PARA {
        unsafe { <TOUCH_ANA_PARA>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - need_des"]
    #[inline(always)]
    pub const fn touch_mux0(self) -> TOUCH_MUX0 {
        unsafe { <TOUCH_MUX0>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - need_des"]
    #[inline(always)]
    pub const fn touch_mux1(self) -> TOUCH_MUX1 {
        unsafe { <TOUCH_MUX1>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - need_des"]
    #[inline(always)]
    pub const fn touch_pad0_th0(self) -> TOUCH_PAD0_TH0 {
        unsafe { <TOUCH_PAD0_TH0>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - need_des"]
    #[inline(always)]
    pub const fn touch_pad0_th1(self) -> TOUCH_PAD0_TH1 {
        unsafe { <TOUCH_PAD0_TH1>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - need_des"]
    #[inline(always)]
    pub const fn touch_pad0_th2(self) -> TOUCH_PAD0_TH2 {
        unsafe { <TOUCH_PAD0_TH2>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - need_des"]
    #[inline(always)]
    pub const fn touch_pad1_th0(self) -> TOUCH_PAD1_TH0 {
        unsafe { <TOUCH_PAD1_TH0>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - need_des"]
    #[inline(always)]
    pub const fn touch_pad1_th1(self) -> TOUCH_PAD1_TH1 {
        unsafe { <TOUCH_PAD1_TH1>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - need_des"]
    #[inline(always)]
    pub const fn touch_pad1_th2(self) -> TOUCH_PAD1_TH2 {
        unsafe { <TOUCH_PAD1_TH2>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - need_des"]
    #[inline(always)]
    pub const fn touch_pad2_th0(self) -> TOUCH_PAD2_TH0 {
        unsafe { <TOUCH_PAD2_TH0>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - need_des"]
    #[inline(always)]
    pub const fn touch_pad2_th1(self) -> TOUCH_PAD2_TH1 {
        unsafe { <TOUCH_PAD2_TH1>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - need_des"]
    #[inline(always)]
    pub const fn touch_pad2_th2(self) -> TOUCH_PAD2_TH2 {
        unsafe { <TOUCH_PAD2_TH2>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - need_des"]
    #[inline(always)]
    pub const fn touch_pad3_th0(self) -> TOUCH_PAD3_TH0 {
        unsafe { <TOUCH_PAD3_TH0>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - need_des"]
    #[inline(always)]
    pub const fn touch_pad3_th1(self) -> TOUCH_PAD3_TH1 {
        unsafe { <TOUCH_PAD3_TH1>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - need_des"]
    #[inline(always)]
    pub const fn touch_pad3_th2(self) -> TOUCH_PAD3_TH2 {
        unsafe { <TOUCH_PAD3_TH2>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - need_des"]
    #[inline(always)]
    pub const fn touch_pad4_th0(self) -> TOUCH_PAD4_TH0 {
        unsafe { <TOUCH_PAD4_TH0>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - need_des"]
    #[inline(always)]
    pub const fn touch_pad4_th1(self) -> TOUCH_PAD4_TH1 {
        unsafe { <TOUCH_PAD4_TH1>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - need_des"]
    #[inline(always)]
    pub const fn touch_pad4_th2(self) -> TOUCH_PAD4_TH2 {
        unsafe { <TOUCH_PAD4_TH2>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - need_des"]
    #[inline(always)]
    pub const fn touch_pad5_th0(self) -> TOUCH_PAD5_TH0 {
        unsafe { <TOUCH_PAD5_TH0>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - need_des"]
    #[inline(always)]
    pub const fn touch_pad5_th1(self) -> TOUCH_PAD5_TH1 {
        unsafe { <TOUCH_PAD5_TH1>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - need_des"]
    #[inline(always)]
    pub const fn touch_pad5_th2(self) -> TOUCH_PAD5_TH2 {
        unsafe { <TOUCH_PAD5_TH2>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - need_des"]
    #[inline(always)]
    pub const fn touch_pad6_th0(self) -> TOUCH_PAD6_TH0 {
        unsafe { <TOUCH_PAD6_TH0>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - need_des"]
    #[inline(always)]
    pub const fn touch_pad6_th1(self) -> TOUCH_PAD6_TH1 {
        unsafe { <TOUCH_PAD6_TH1>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - need_des"]
    #[inline(always)]
    pub const fn touch_pad6_th2(self) -> TOUCH_PAD6_TH2 {
        unsafe { <TOUCH_PAD6_TH2>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - need_des"]
    #[inline(always)]
    pub const fn touch_pad7_th0(self) -> TOUCH_PAD7_TH0 {
        unsafe { <TOUCH_PAD7_TH0>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - need_des"]
    #[inline(always)]
    pub const fn touch_pad7_th1(self) -> TOUCH_PAD7_TH1 {
        unsafe { <TOUCH_PAD7_TH1>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - need_des"]
    #[inline(always)]
    pub const fn touch_pad7_th2(self) -> TOUCH_PAD7_TH2 {
        unsafe { <TOUCH_PAD7_TH2>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - need_des"]
    #[inline(always)]
    pub const fn touch_pad8_th0(self) -> TOUCH_PAD8_TH0 {
        unsafe { <TOUCH_PAD8_TH0>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - need_des"]
    #[inline(always)]
    pub const fn touch_pad8_th1(self) -> TOUCH_PAD8_TH1 {
        unsafe { <TOUCH_PAD8_TH1>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - need_des"]
    #[inline(always)]
    pub const fn touch_pad8_th2(self) -> TOUCH_PAD8_TH2 {
        unsafe { <TOUCH_PAD8_TH2>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - need_des"]
    #[inline(always)]
    pub const fn touch_pad9_th0(self) -> TOUCH_PAD9_TH0 {
        unsafe { <TOUCH_PAD9_TH0>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - need_des"]
    #[inline(always)]
    pub const fn touch_pad9_th1(self) -> TOUCH_PAD9_TH1 {
        unsafe { <TOUCH_PAD9_TH1>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - need_des"]
    #[inline(always)]
    pub const fn touch_pad9_th2(self) -> TOUCH_PAD9_TH2 {
        unsafe { <TOUCH_PAD9_TH2>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - need_des"]
    #[inline(always)]
    pub const fn touch_pad10_th0(self) -> TOUCH_PAD10_TH0 {
        unsafe { <TOUCH_PAD10_TH0>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - need_des"]
    #[inline(always)]
    pub const fn touch_pad10_th1(self) -> TOUCH_PAD10_TH1 {
        unsafe { <TOUCH_PAD10_TH1>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - need_des"]
    #[inline(always)]
    pub const fn touch_pad10_th2(self) -> TOUCH_PAD10_TH2 {
        unsafe { <TOUCH_PAD10_TH2>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - need_des"]
    #[inline(always)]
    pub const fn touch_pad11_th0(self) -> TOUCH_PAD11_TH0 {
        unsafe { <TOUCH_PAD11_TH0>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - need_des"]
    #[inline(always)]
    pub const fn touch_pad11_th1(self) -> TOUCH_PAD11_TH1 {
        unsafe { <TOUCH_PAD11_TH1>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - need_des"]
    #[inline(always)]
    pub const fn touch_pad11_th2(self) -> TOUCH_PAD11_TH2 {
        unsafe { <TOUCH_PAD11_TH2>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - need_des"]
    #[inline(always)]
    pub const fn touch_pad12_th0(self) -> TOUCH_PAD12_TH0 {
        unsafe { <TOUCH_PAD12_TH0>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - need_des"]
    #[inline(always)]
    pub const fn touch_pad12_th1(self) -> TOUCH_PAD12_TH1 {
        unsafe { <TOUCH_PAD12_TH1>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - need_des"]
    #[inline(always)]
    pub const fn touch_pad12_th2(self) -> TOUCH_PAD12_TH2 {
        unsafe { <TOUCH_PAD12_TH2>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - need_des"]
    #[inline(always)]
    pub const fn touch_pad13_th0(self) -> TOUCH_PAD13_TH0 {
        unsafe { <TOUCH_PAD13_TH0>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - need_des"]
    #[inline(always)]
    pub const fn touch_pad13_th1(self) -> TOUCH_PAD13_TH1 {
        unsafe { <TOUCH_PAD13_TH1>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - need_des"]
    #[inline(always)]
    pub const fn touch_pad13_th2(self) -> TOUCH_PAD13_TH2 {
        unsafe { <TOUCH_PAD13_TH2>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - need_des"]
    #[inline(always)]
    pub const fn touch_pad14_th0(self) -> TOUCH_PAD14_TH0 {
        unsafe { <TOUCH_PAD14_TH0>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - need_des"]
    #[inline(always)]
    pub const fn touch_pad14_th1(self) -> TOUCH_PAD14_TH1 {
        unsafe { <TOUCH_PAD14_TH1>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - need_des"]
    #[inline(always)]
    pub const fn touch_pad14_th2(self) -> TOUCH_PAD14_TH2 {
        unsafe { <TOUCH_PAD14_TH2>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1fc - Touch Control Register"]
    #[inline(always)]
    pub const fn touch_ctrl(self) -> TOUCH_CTRL {
        unsafe { <TOUCH_CTRL>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x0ffc_0100`. Fields: [`R`](bod_mode0_cntl::R), [`W`](bod_mode0_cntl::W)."]
pub type BOD_MODE0_CNTL = crate::Reg<bod_mode0_cntl::BOD_MODE0_CNTL_SPEC>;
#[doc = "need_des"]
pub mod bod_mode0_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](bod_mode1_cntl::R), [`W`](bod_mode1_cntl::W)."]
pub type BOD_MODE1_CNTL = crate::Reg<bod_mode1_cntl::BOD_MODE1_CNTL_SPEC>;
#[doc = "need_des"]
pub mod bod_mode1_cntl;
#[doc = "need_des\n\nRead-write, reset value `0x0400_00ff`. Fields: [`R`](vdd_source_cntl::R), [`W`](vdd_source_cntl::W)."]
pub type VDD_SOURCE_CNTL = crate::Reg<vdd_source_cntl::VDD_SOURCE_CNTL_SPEC>;
#[doc = "need_des"]
pub mod vdd_source_cntl;
#[doc = "need_des\n\nRead-write, reset value `0xffc0_0000`. Fields: [`R`](vddbat_bod_cntl::R), [`W`](vddbat_bod_cntl::W)."]
pub type VDDBAT_BOD_CNTL = crate::Reg<vddbat_bod_cntl::VDDBAT_BOD_CNTL_SPEC>;
#[doc = "need_des"]
pub mod vddbat_bod_cntl;
#[doc = "need_des\n\nRead-write, reset value `0xffc0_0000`. Fields: [`R`](vddbat_charge_cntl::R), [`W`](vddbat_charge_cntl::W)."]
pub type VDDBAT_CHARGE_CNTL = crate::Reg<vddbat_charge_cntl::VDDBAT_CHARGE_CNTL_SPEC>;
#[doc = "need_des"]
pub mod vddbat_charge_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](ck_glitch_cntl::R), [`W`](ck_glitch_cntl::W)."]
pub type CK_GLITCH_CNTL = crate::Reg<ck_glitch_cntl::CK_GLITCH_CNTL_SPEC>;
#[doc = "need_des"]
pub mod ck_glitch_cntl;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pg_glitch_cntl::R), [`W`](pg_glitch_cntl::W)."]
pub type PG_GLITCH_CNTL = crate::Reg<pg_glitch_cntl::PG_GLITCH_CNTL_SPEC>;
#[doc = "need_des"]
pub mod pg_glitch_cntl;
#[doc = "need_des\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](fib_enable::R), [`W`](fib_enable::W)."]
pub type FIB_ENABLE = crate::Reg<fib_enable::FIB_ENABLE_SPEC>;
#[doc = "need_des"]
pub mod fib_enable;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "need_des"]
pub mod int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod int_clr;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_raw::R), [`W`](lp_int_raw::W)."]
pub type LP_INT_RAW = crate::Reg<lp_int_raw::LP_INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod lp_int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](lp_int_st::R)."]
pub type LP_INT_ST = crate::Reg<lp_int_st::LP_INT_ST_SPEC>;
#[doc = "need_des"]
pub mod lp_int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](lp_int_ena::R), [`W`](lp_int_ena::W)."]
pub type LP_INT_ENA = crate::Reg<lp_int_ena::LP_INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod lp_int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](lp_int_clr::W)."]
pub type LP_INT_CLR = crate::Reg<lp_int_clr::LP_INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod lp_int_clr;
#[doc = "need_des\n\nRead-write, reset value `0x0641_9064`. Fields: [`R`](touch_approach_work_meas_num::R), [`W`](touch_approach_work_meas_num::W)."]
pub type TOUCH_APPROACH_WORK_MEAS_NUM =
    crate::Reg<touch_approach_work_meas_num::TOUCH_APPROACH_WORK_MEAS_NUM_SPEC>;
#[doc = "need_des"]
pub mod touch_approach_work_meas_num;
#[doc = "need_des\n\nRead-write, reset value `0x0008_0000`. Fields: [`R`](touch_scan_ctrl1::R), [`W`](touch_scan_ctrl1::W)."]
pub type TOUCH_SCAN_CTRL1 = crate::Reg<touch_scan_ctrl1::TOUCH_SCAN_CTRL1_SPEC>;
#[doc = "need_des"]
pub mod touch_scan_ctrl1;
#[doc = "need_des\n\nRead-write, reset value `0x37bf_ffc0`. Fields: [`R`](touch_scan_ctrl2::R), [`W`](touch_scan_ctrl2::W)."]
pub type TOUCH_SCAN_CTRL2 = crate::Reg<touch_scan_ctrl2::TOUCH_SCAN_CTRL2_SPEC>;
#[doc = "need_des"]
pub mod touch_scan_ctrl2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_work::R), [`W`](touch_work::W)."]
pub type TOUCH_WORK = crate::Reg<touch_work::TOUCH_WORK_SPEC>;
#[doc = "need_des"]
pub mod touch_work;
#[doc = "need_des\n\nRead-write, reset value `0x0641_9064`. Fields: [`R`](touch_work_meas_num::R), [`W`](touch_work_meas_num::W)."]
pub type TOUCH_WORK_MEAS_NUM = crate::Reg<touch_work_meas_num::TOUCH_WORK_MEAS_NUM_SPEC>;
#[doc = "need_des"]
pub mod touch_work_meas_num;
#[doc = "need_des\n\nRead-write, reset value `0x6a0a_0200`. Fields: [`R`](touch_filter1::R), [`W`](touch_filter1::W)."]
pub type TOUCH_FILTER1 = crate::Reg<touch_filter1::TOUCH_FILTER1_SPEC>;
#[doc = "need_des"]
pub mod touch_filter1;
#[doc = "need_des\n\nRead-write, reset value `0x1fff_8000`. Fields: [`R`](touch_filter2::R), [`W`](touch_filter2::W)."]
pub type TOUCH_FILTER2 = crate::Reg<touch_filter2::TOUCH_FILTER2_SPEC>;
#[doc = "need_des"]
pub mod touch_filter2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_filter3::R), [`W`](touch_filter3::W)."]
pub type TOUCH_FILTER3 = crate::Reg<touch_filter3::TOUCH_FILTER3_SPEC>;
#[doc = "need_des"]
pub mod touch_filter3;
#[doc = "need_des\n\nRead-write, reset value `0x001e_0000`. Fields: [`R`](touch_slp0::R), [`W`](touch_slp0::W)."]
pub type TOUCH_SLP0 = crate::Reg<touch_slp0::TOUCH_SLP0_SPEC>;
#[doc = "need_des"]
pub mod touch_slp0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_slp1::R), [`W`](touch_slp1::W)."]
pub type TOUCH_SLP1 = crate::Reg<touch_slp1::TOUCH_SLP1_SPEC>;
#[doc = "need_des"]
pub mod touch_slp1;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](touch_clr::W)."]
pub type TOUCH_CLR = crate::Reg<touch_clr::TOUCH_CLR_SPEC>;
#[doc = "need_des"]
pub mod touch_clr;
#[doc = "need_des\n\nRead-write, reset value `0x0fff`. Fields: [`R`](touch_approach::R), [`W`](touch_approach::W)."]
pub type TOUCH_APPROACH = crate::Reg<touch_approach::TOUCH_APPROACH_SPEC>;
#[doc = "need_des"]
pub mod touch_approach;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_freq0_scan_para::R), [`W`](touch_freq0_scan_para::W)."]
pub type TOUCH_FREQ0_SCAN_PARA = crate::Reg<touch_freq0_scan_para::TOUCH_FREQ0_SCAN_PARA_SPEC>;
#[doc = "need_des"]
pub mod touch_freq0_scan_para;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_freq1_scan_para::R), [`W`](touch_freq1_scan_para::W)."]
pub type TOUCH_FREQ1_SCAN_PARA = crate::Reg<touch_freq1_scan_para::TOUCH_FREQ1_SCAN_PARA_SPEC>;
#[doc = "need_des"]
pub mod touch_freq1_scan_para;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_freq2_scan_para::R), [`W`](touch_freq2_scan_para::W)."]
pub type TOUCH_FREQ2_SCAN_PARA = crate::Reg<touch_freq2_scan_para::TOUCH_FREQ2_SCAN_PARA_SPEC>;
#[doc = "need_des"]
pub mod touch_freq2_scan_para;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_ana_para::R), [`W`](touch_ana_para::W)."]
pub type TOUCH_ANA_PARA = crate::Reg<touch_ana_para::TOUCH_ANA_PARA_SPEC>;
#[doc = "need_des"]
pub mod touch_ana_para;
#[doc = "need_des\n\nRead-write, reset value `0x2000_0000`. Fields: [`R`](touch_mux0::R), [`W`](touch_mux0::W)."]
pub type TOUCH_MUX0 = crate::Reg<touch_mux0::TOUCH_MUX0_SPEC>;
#[doc = "need_des"]
pub mod touch_mux0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_mux1::R), [`W`](touch_mux1::W)."]
pub type TOUCH_MUX1 = crate::Reg<touch_mux1::TOUCH_MUX1_SPEC>;
#[doc = "need_des"]
pub mod touch_mux1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad0_th0::R), [`W`](touch_pad0_th0::W)."]
pub type TOUCH_PAD0_TH0 = crate::Reg<touch_pad0_th0::TOUCH_PAD0_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad0_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad0_th1::R), [`W`](touch_pad0_th1::W)."]
pub type TOUCH_PAD0_TH1 = crate::Reg<touch_pad0_th1::TOUCH_PAD0_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad0_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad0_th2::R), [`W`](touch_pad0_th2::W)."]
pub type TOUCH_PAD0_TH2 = crate::Reg<touch_pad0_th2::TOUCH_PAD0_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad0_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad1_th0::R), [`W`](touch_pad1_th0::W)."]
pub type TOUCH_PAD1_TH0 = crate::Reg<touch_pad1_th0::TOUCH_PAD1_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad1_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad1_th1::R), [`W`](touch_pad1_th1::W)."]
pub type TOUCH_PAD1_TH1 = crate::Reg<touch_pad1_th1::TOUCH_PAD1_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad1_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad1_th2::R), [`W`](touch_pad1_th2::W)."]
pub type TOUCH_PAD1_TH2 = crate::Reg<touch_pad1_th2::TOUCH_PAD1_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad1_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad2_th0::R), [`W`](touch_pad2_th0::W)."]
pub type TOUCH_PAD2_TH0 = crate::Reg<touch_pad2_th0::TOUCH_PAD2_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad2_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad2_th1::R), [`W`](touch_pad2_th1::W)."]
pub type TOUCH_PAD2_TH1 = crate::Reg<touch_pad2_th1::TOUCH_PAD2_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad2_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad2_th2::R), [`W`](touch_pad2_th2::W)."]
pub type TOUCH_PAD2_TH2 = crate::Reg<touch_pad2_th2::TOUCH_PAD2_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad2_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad3_th0::R), [`W`](touch_pad3_th0::W)."]
pub type TOUCH_PAD3_TH0 = crate::Reg<touch_pad3_th0::TOUCH_PAD3_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad3_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad3_th1::R), [`W`](touch_pad3_th1::W)."]
pub type TOUCH_PAD3_TH1 = crate::Reg<touch_pad3_th1::TOUCH_PAD3_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad3_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad3_th2::R), [`W`](touch_pad3_th2::W)."]
pub type TOUCH_PAD3_TH2 = crate::Reg<touch_pad3_th2::TOUCH_PAD3_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad3_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad4_th0::R), [`W`](touch_pad4_th0::W)."]
pub type TOUCH_PAD4_TH0 = crate::Reg<touch_pad4_th0::TOUCH_PAD4_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad4_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad4_th1::R), [`W`](touch_pad4_th1::W)."]
pub type TOUCH_PAD4_TH1 = crate::Reg<touch_pad4_th1::TOUCH_PAD4_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad4_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad4_th2::R), [`W`](touch_pad4_th2::W)."]
pub type TOUCH_PAD4_TH2 = crate::Reg<touch_pad4_th2::TOUCH_PAD4_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad4_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad5_th0::R), [`W`](touch_pad5_th0::W)."]
pub type TOUCH_PAD5_TH0 = crate::Reg<touch_pad5_th0::TOUCH_PAD5_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad5_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad5_th1::R), [`W`](touch_pad5_th1::W)."]
pub type TOUCH_PAD5_TH1 = crate::Reg<touch_pad5_th1::TOUCH_PAD5_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad5_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad5_th2::R), [`W`](touch_pad5_th2::W)."]
pub type TOUCH_PAD5_TH2 = crate::Reg<touch_pad5_th2::TOUCH_PAD5_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad5_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad6_th0::R), [`W`](touch_pad6_th0::W)."]
pub type TOUCH_PAD6_TH0 = crate::Reg<touch_pad6_th0::TOUCH_PAD6_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad6_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad6_th1::R), [`W`](touch_pad6_th1::W)."]
pub type TOUCH_PAD6_TH1 = crate::Reg<touch_pad6_th1::TOUCH_PAD6_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad6_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad6_th2::R), [`W`](touch_pad6_th2::W)."]
pub type TOUCH_PAD6_TH2 = crate::Reg<touch_pad6_th2::TOUCH_PAD6_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad6_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad7_th0::R), [`W`](touch_pad7_th0::W)."]
pub type TOUCH_PAD7_TH0 = crate::Reg<touch_pad7_th0::TOUCH_PAD7_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad7_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad7_th1::R), [`W`](touch_pad7_th1::W)."]
pub type TOUCH_PAD7_TH1 = crate::Reg<touch_pad7_th1::TOUCH_PAD7_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad7_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad7_th2::R), [`W`](touch_pad7_th2::W)."]
pub type TOUCH_PAD7_TH2 = crate::Reg<touch_pad7_th2::TOUCH_PAD7_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad7_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad8_th0::R), [`W`](touch_pad8_th0::W)."]
pub type TOUCH_PAD8_TH0 = crate::Reg<touch_pad8_th0::TOUCH_PAD8_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad8_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad8_th1::R), [`W`](touch_pad8_th1::W)."]
pub type TOUCH_PAD8_TH1 = crate::Reg<touch_pad8_th1::TOUCH_PAD8_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad8_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad8_th2::R), [`W`](touch_pad8_th2::W)."]
pub type TOUCH_PAD8_TH2 = crate::Reg<touch_pad8_th2::TOUCH_PAD8_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad8_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad9_th0::R), [`W`](touch_pad9_th0::W)."]
pub type TOUCH_PAD9_TH0 = crate::Reg<touch_pad9_th0::TOUCH_PAD9_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad9_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad9_th1::R), [`W`](touch_pad9_th1::W)."]
pub type TOUCH_PAD9_TH1 = crate::Reg<touch_pad9_th1::TOUCH_PAD9_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad9_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad9_th2::R), [`W`](touch_pad9_th2::W)."]
pub type TOUCH_PAD9_TH2 = crate::Reg<touch_pad9_th2::TOUCH_PAD9_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad9_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad10_th0::R), [`W`](touch_pad10_th0::W)."]
pub type TOUCH_PAD10_TH0 = crate::Reg<touch_pad10_th0::TOUCH_PAD10_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad10_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad10_th1::R), [`W`](touch_pad10_th1::W)."]
pub type TOUCH_PAD10_TH1 = crate::Reg<touch_pad10_th1::TOUCH_PAD10_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad10_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad10_th2::R), [`W`](touch_pad10_th2::W)."]
pub type TOUCH_PAD10_TH2 = crate::Reg<touch_pad10_th2::TOUCH_PAD10_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad10_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad11_th0::R), [`W`](touch_pad11_th0::W)."]
pub type TOUCH_PAD11_TH0 = crate::Reg<touch_pad11_th0::TOUCH_PAD11_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad11_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad11_th1::R), [`W`](touch_pad11_th1::W)."]
pub type TOUCH_PAD11_TH1 = crate::Reg<touch_pad11_th1::TOUCH_PAD11_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad11_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad11_th2::R), [`W`](touch_pad11_th2::W)."]
pub type TOUCH_PAD11_TH2 = crate::Reg<touch_pad11_th2::TOUCH_PAD11_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad11_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad12_th0::R), [`W`](touch_pad12_th0::W)."]
pub type TOUCH_PAD12_TH0 = crate::Reg<touch_pad12_th0::TOUCH_PAD12_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad12_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad12_th1::R), [`W`](touch_pad12_th1::W)."]
pub type TOUCH_PAD12_TH1 = crate::Reg<touch_pad12_th1::TOUCH_PAD12_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad12_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad12_th2::R), [`W`](touch_pad12_th2::W)."]
pub type TOUCH_PAD12_TH2 = crate::Reg<touch_pad12_th2::TOUCH_PAD12_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad12_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad13_th0::R), [`W`](touch_pad13_th0::W)."]
pub type TOUCH_PAD13_TH0 = crate::Reg<touch_pad13_th0::TOUCH_PAD13_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad13_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad13_th1::R), [`W`](touch_pad13_th1::W)."]
pub type TOUCH_PAD13_TH1 = crate::Reg<touch_pad13_th1::TOUCH_PAD13_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad13_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad13_th2::R), [`W`](touch_pad13_th2::W)."]
pub type TOUCH_PAD13_TH2 = crate::Reg<touch_pad13_th2::TOUCH_PAD13_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad13_th2;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad14_th0::R), [`W`](touch_pad14_th0::W)."]
pub type TOUCH_PAD14_TH0 = crate::Reg<touch_pad14_th0::TOUCH_PAD14_TH0_SPEC>;
#[doc = "need_des"]
pub mod touch_pad14_th0;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad14_th1::R), [`W`](touch_pad14_th1::W)."]
pub type TOUCH_PAD14_TH1 = crate::Reg<touch_pad14_th1::TOUCH_PAD14_TH1_SPEC>;
#[doc = "need_des"]
pub mod touch_pad14_th1;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](touch_pad14_th2::R), [`W`](touch_pad14_th2::W)."]
pub type TOUCH_PAD14_TH2 = crate::Reg<touch_pad14_th2::TOUCH_PAD14_TH2_SPEC>;
#[doc = "need_des"]
pub mod touch_pad14_th2;
#[doc = "Touch Control Register\n\nRead-write, reset value `0x40`. Fields: [`R`](touch_ctrl::R), [`W`](touch_ctrl::W)."]
pub type TOUCH_CTRL = crate::Reg<touch_ctrl::TOUCH_CTRL_SPEC>;
#[doc = "Touch Control Register"]
pub mod touch_ctrl;
#[doc = "need_des\n\nRead-write, reset value `0x0025_0220`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
