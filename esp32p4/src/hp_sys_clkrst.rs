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
    #[doc = "0x00 - Reserved"]
    #[inline(always)]
    pub const fn clk_en0(self) -> CLK_EN0 {
        unsafe { <CLK_EN0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Reserved"]
    #[inline(always)]
    pub const fn root_clk_ctrl0(self) -> ROOT_CLK_CTRL0 {
        unsafe { <ROOT_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Reserved"]
    #[inline(always)]
    pub const fn root_clk_ctrl1(self) -> ROOT_CLK_CTRL1 {
        unsafe { <ROOT_CLK_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Reserved"]
    #[inline(always)]
    pub const fn root_clk_ctrl2(self) -> ROOT_CLK_CTRL2 {
        unsafe { <ROOT_CLK_CTRL2>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Reserved"]
    #[inline(always)]
    pub const fn root_clk_ctrl3(self) -> ROOT_CLK_CTRL3 {
        unsafe { <ROOT_CLK_CTRL3>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Reserved"]
    #[inline(always)]
    pub const fn soc_clk_ctrl0(self) -> SOC_CLK_CTRL0 {
        unsafe { <SOC_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Reserved"]
    #[inline(always)]
    pub const fn soc_clk_ctrl1(self) -> SOC_CLK_CTRL1 {
        unsafe { <SOC_CLK_CTRL1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Reserved"]
    #[inline(always)]
    pub const fn soc_clk_ctrl2(self) -> SOC_CLK_CTRL2 {
        unsafe { <SOC_CLK_CTRL2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Reserved"]
    #[inline(always)]
    pub const fn soc_clk_ctrl3(self) -> SOC_CLK_CTRL3 {
        unsafe { <SOC_CLK_CTRL3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Reserved"]
    #[inline(always)]
    pub const fn ref_clk_ctrl0(self) -> REF_CLK_CTRL0 {
        unsafe { <REF_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Reserved"]
    #[inline(always)]
    pub const fn ref_clk_ctrl1(self) -> REF_CLK_CTRL1 {
        unsafe { <REF_CLK_CTRL1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Reserved"]
    #[inline(always)]
    pub const fn ref_clk_ctrl2(self) -> REF_CLK_CTRL2 {
        unsafe { <REF_CLK_CTRL2>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl00(self) -> PERI_CLK_CTRL00 {
        unsafe { <PERI_CLK_CTRL00>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl01(self) -> PERI_CLK_CTRL01 {
        unsafe { <PERI_CLK_CTRL01>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl02(self) -> PERI_CLK_CTRL02 {
        unsafe { <PERI_CLK_CTRL02>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl03(self) -> PERI_CLK_CTRL03 {
        unsafe { <PERI_CLK_CTRL03>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl10(self) -> PERI_CLK_CTRL10 {
        unsafe { <PERI_CLK_CTRL10>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl11(self) -> PERI_CLK_CTRL11 {
        unsafe { <PERI_CLK_CTRL11>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl12(self) -> PERI_CLK_CTRL12 {
        unsafe { <PERI_CLK_CTRL12>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl13(self) -> PERI_CLK_CTRL13 {
        unsafe { <PERI_CLK_CTRL13>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl14(self) -> PERI_CLK_CTRL14 {
        unsafe { <PERI_CLK_CTRL14>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl15(self) -> PERI_CLK_CTRL15 {
        unsafe { <PERI_CLK_CTRL15>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl16(self) -> PERI_CLK_CTRL16 {
        unsafe { <PERI_CLK_CTRL16>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl17(self) -> PERI_CLK_CTRL17 {
        unsafe { <PERI_CLK_CTRL17>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl18(self) -> PERI_CLK_CTRL18 {
        unsafe { <PERI_CLK_CTRL18>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl19(self) -> PERI_CLK_CTRL19 {
        unsafe { <PERI_CLK_CTRL19>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl110(self) -> PERI_CLK_CTRL110 {
        unsafe { <PERI_CLK_CTRL110>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl111(self) -> PERI_CLK_CTRL111 {
        unsafe { <PERI_CLK_CTRL111>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl112(self) -> PERI_CLK_CTRL112 {
        unsafe { <PERI_CLK_CTRL112>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl113(self) -> PERI_CLK_CTRL113 {
        unsafe { <PERI_CLK_CTRL113>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl114(self) -> PERI_CLK_CTRL114 {
        unsafe { <PERI_CLK_CTRL114>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl115(self) -> PERI_CLK_CTRL115 {
        unsafe { <PERI_CLK_CTRL115>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl116(self) -> PERI_CLK_CTRL116 {
        unsafe { <PERI_CLK_CTRL116>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl117(self) -> PERI_CLK_CTRL117 {
        unsafe { <PERI_CLK_CTRL117>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl118(self) -> PERI_CLK_CTRL118 {
        unsafe { <PERI_CLK_CTRL118>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl119(self) -> PERI_CLK_CTRL119 {
        unsafe { <PERI_CLK_CTRL119>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl120(self) -> PERI_CLK_CTRL120 {
        unsafe { <PERI_CLK_CTRL120>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl20(self) -> PERI_CLK_CTRL20 {
        unsafe { <PERI_CLK_CTRL20>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl21(self) -> PERI_CLK_CTRL21 {
        unsafe { <PERI_CLK_CTRL21>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl22(self) -> PERI_CLK_CTRL22 {
        unsafe { <PERI_CLK_CTRL22>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl23(self) -> PERI_CLK_CTRL23 {
        unsafe { <PERI_CLK_CTRL23>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl24(self) -> PERI_CLK_CTRL24 {
        unsafe { <PERI_CLK_CTRL24>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl25(self) -> PERI_CLK_CTRL25 {
        unsafe { <PERI_CLK_CTRL25>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl26(self) -> PERI_CLK_CTRL26 {
        unsafe { <PERI_CLK_CTRL26>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Reserved"]
    #[inline(always)]
    pub const fn peri_clk_ctrl27(self) -> PERI_CLK_CTRL27 {
        unsafe { <PERI_CLK_CTRL27>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Reserved"]
    #[inline(always)]
    pub const fn clk_force_on_ctrl0(self) -> CLK_FORCE_ON_CTRL0 {
        unsafe { <CLK_FORCE_ON_CTRL0>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Reserved"]
    #[inline(always)]
    pub const fn dpa_ctrl0(self) -> DPA_CTRL0 {
        unsafe { <DPA_CTRL0>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - Reserved"]
    #[inline(always)]
    pub const fn ana_pll_ctrl0(self) -> ANA_PLL_CTRL0 {
        unsafe { <ANA_PLL_CTRL0>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Reserved"]
    #[inline(always)]
    pub const fn hp_rst_en0(self) -> HP_RST_EN0 {
        unsafe { <HP_RST_EN0>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Reserved"]
    #[inline(always)]
    pub const fn hp_rst_en1(self) -> HP_RST_EN1 {
        unsafe { <HP_RST_EN1>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Reserved"]
    #[inline(always)]
    pub const fn hp_rst_en2(self) -> HP_RST_EN2 {
        unsafe { <HP_RST_EN2>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - Reserved"]
    #[inline(always)]
    pub const fn hp_force_norst0(self) -> HP_FORCE_NORST0 {
        unsafe { <HP_FORCE_NORST0>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - Reserved"]
    #[inline(always)]
    pub const fn hp_force_norst1(self) -> HP_FORCE_NORST1 {
        unsafe { <HP_FORCE_NORST1>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - Reserved"]
    #[inline(always)]
    pub const fn hpwdt_core0_rst_ctrl0(self) -> HPWDT_CORE0_RST_CTRL0 {
        unsafe { <HPWDT_CORE0_RST_CTRL0>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Reserved"]
    #[inline(always)]
    pub const fn hpwdt_core1_rst_ctrl0(self) -> HPWDT_CORE1_RST_CTRL0 {
        unsafe { <HPWDT_CORE1_RST_CTRL0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - CPU Source Frequency"]
    #[inline(always)]
    pub const fn cpu_src_freq0(self) -> CPU_SRC_FREQ0 {
        unsafe { <CPU_SRC_FREQ0>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - CPU Clock Status"]
    #[inline(always)]
    pub const fn cpu_clk_status0(self) -> CPU_CLK_STATUS0 {
        unsafe { <CPU_CLK_STATUS0>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - Reserved"]
    #[inline(always)]
    pub const fn dbg_clk_ctrl0(self) -> DBG_CLK_CTRL0 {
        unsafe { <DBG_CLK_CTRL0>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Reserved"]
    #[inline(always)]
    pub const fn dbg_clk_ctrl1(self) -> DBG_CLK_CTRL1 {
        unsafe { <DBG_CLK_CTRL1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - Reserved"]
    #[inline(always)]
    pub const fn hpcore_wdt_reset_source0(self) -> HPCORE_WDT_RESET_SOURCE0 {
        unsafe { <HPCORE_WDT_RESET_SOURCE0>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - Reserved"]
    #[inline(always)]
    pub const fn axi_perf_mon_clkrst_ctrl0(self) -> AXI_PERF_MON_CLKRST_CTRL0 {
        unsafe { <AXI_PERF_MON_CLKRST_CTRL0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - Reserved"]
    #[inline(always)]
    pub const fn cpu_waiti_ctrl0(self) -> CPU_WAITI_CTRL0 {
        unsafe { <CPU_WAITI_CTRL0>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
}
#[doc = "Reserved\n\nRead-write, reset value `0x01`. Fields: [`R`](clk_en0::R), [`W`](clk_en0::W)."]
pub type CLK_EN0 = crate::Reg<clk_en0::CLK_EN0_SPEC>;
#[doc = "Reserved"]
pub mod clk_en0;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](root_clk_ctrl0::R), [`W`](root_clk_ctrl0::W)."]
pub type ROOT_CLK_CTRL0 = crate::Reg<root_clk_ctrl0::ROOT_CLK_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod root_clk_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0x01`. Fields: [`R`](root_clk_ctrl1::R), [`W`](root_clk_ctrl1::W)."]
pub type ROOT_CLK_CTRL1 = crate::Reg<root_clk_ctrl1::ROOT_CLK_CTRL1_SPEC>;
#[doc = "Reserved"]
pub mod root_clk_ctrl1;
#[doc = "Reserved\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](root_clk_ctrl2::R), [`W`](root_clk_ctrl2::W)."]
pub type ROOT_CLK_CTRL2 = crate::Reg<root_clk_ctrl2::ROOT_CLK_CTRL2_SPEC>;
#[doc = "Reserved"]
pub mod root_clk_ctrl2;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](root_clk_ctrl3::R), [`W`](root_clk_ctrl3::W)."]
pub type ROOT_CLK_CTRL3 = crate::Reg<root_clk_ctrl3::ROOT_CLK_CTRL3_SPEC>;
#[doc = "Reserved"]
pub mod root_clk_ctrl3;
#[doc = "Reserved\n\nRead-write, reset value `0xe6df_97af`. Fields: [`R`](soc_clk_ctrl0::R), [`W`](soc_clk_ctrl0::W)."]
pub type SOC_CLK_CTRL0 = crate::Reg<soc_clk_ctrl0::SOC_CLK_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod soc_clk_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0x7c7f_001f`. Fields: [`R`](soc_clk_ctrl1::R), [`W`](soc_clk_ctrl1::W)."]
pub type SOC_CLK_CTRL1 = crate::Reg<soc_clk_ctrl1::SOC_CLK_CTRL1_SPEC>;
#[doc = "Reserved"]
pub mod soc_clk_ctrl1;
#[doc = "Reserved\n\nRead-write, reset value `0x20f8_0fde`. Fields: [`R`](soc_clk_ctrl2::R), [`W`](soc_clk_ctrl2::W)."]
pub type SOC_CLK_CTRL2 = crate::Reg<soc_clk_ctrl2::SOC_CLK_CTRL2_SPEC>;
#[doc = "Reserved"]
pub mod soc_clk_ctrl2;
#[doc = "Reserved\n\nRead-write, reset value `0x18`. Fields: [`R`](soc_clk_ctrl3::R), [`W`](soc_clk_ctrl3::W)."]
pub type SOC_CLK_CTRL3 = crate::Reg<soc_clk_ctrl3::SOC_CLK_CTRL3_SPEC>;
#[doc = "Reserved"]
pub mod soc_clk_ctrl3;
#[doc = "Reserved\n\nRead-write, reset value `0x0201_1309`. Fields: [`R`](ref_clk_ctrl0::R), [`W`](ref_clk_ctrl0::W)."]
pub type REF_CLK_CTRL0 = crate::Reg<ref_clk_ctrl0::REF_CLK_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod ref_clk_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0x5817_0503`. Fields: [`R`](ref_clk_ctrl1::R), [`W`](ref_clk_ctrl1::W)."]
pub type REF_CLK_CTRL1 = crate::Reg<ref_clk_ctrl1::REF_CLK_CTRL1_SPEC>;
#[doc = "Reserved"]
pub mod ref_clk_ctrl1;
#[doc = "Reserved\n\nRead-write, reset value `0x0115`. Fields: [`R`](ref_clk_ctrl2::R), [`W`](ref_clk_ctrl2::W)."]
pub type REF_CLK_CTRL2 = crate::Reg<ref_clk_ctrl2::REF_CLK_CTRL2_SPEC>;
#[doc = "Reserved"]
pub mod ref_clk_ctrl2;
#[doc = "Reserved\n\nRead-write, reset value `0xc03c`. Fields: [`R`](peri_clk_ctrl00::R), [`W`](peri_clk_ctrl00::W)."]
pub type PERI_CLK_CTRL00 = crate::Reg<peri_clk_ctrl00::PERI_CLK_CTRL00_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl00;
#[doc = "Reserved\n\nRead-write, reset value `0x0401`. Fields: [`R`](peri_clk_ctrl01::R), [`W`](peri_clk_ctrl01::W)."]
pub type PERI_CLK_CTRL01 = crate::Reg<peri_clk_ctrl01::PERI_CLK_CTRL01_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl01;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl02::R), [`W`](peri_clk_ctrl02::W)."]
pub type PERI_CLK_CTRL02 = crate::Reg<peri_clk_ctrl02::PERI_CLK_CTRL02_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl02;
#[doc = "Reserved\n\nRead-write, reset value `0x0008_0000`. Fields: [`R`](peri_clk_ctrl03::R), [`W`](peri_clk_ctrl03::W)."]
pub type PERI_CLK_CTRL03 = crate::Reg<peri_clk_ctrl03::PERI_CLK_CTRL03_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl03;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl10::R), [`W`](peri_clk_ctrl10::W)."]
pub type PERI_CLK_CTRL10 = crate::Reg<peri_clk_ctrl10::PERI_CLK_CTRL10_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl10;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl11::R), [`W`](peri_clk_ctrl11::W)."]
pub type PERI_CLK_CTRL11 = crate::Reg<peri_clk_ctrl11::PERI_CLK_CTRL11_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl11;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl12::R), [`W`](peri_clk_ctrl12::W)."]
pub type PERI_CLK_CTRL12 = crate::Reg<peri_clk_ctrl12::PERI_CLK_CTRL12_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl12;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl13::R), [`W`](peri_clk_ctrl13::W)."]
pub type PERI_CLK_CTRL13 = crate::Reg<peri_clk_ctrl13::PERI_CLK_CTRL13_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl13;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl14::R), [`W`](peri_clk_ctrl14::W)."]
pub type PERI_CLK_CTRL14 = crate::Reg<peri_clk_ctrl14::PERI_CLK_CTRL14_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl14;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl15::R), [`W`](peri_clk_ctrl15::W)."]
pub type PERI_CLK_CTRL15 = crate::Reg<peri_clk_ctrl15::PERI_CLK_CTRL15_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl15;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl16::R), [`W`](peri_clk_ctrl16::W)."]
pub type PERI_CLK_CTRL16 = crate::Reg<peri_clk_ctrl16::PERI_CLK_CTRL16_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl16;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl17::R), [`W`](peri_clk_ctrl17::W)."]
pub type PERI_CLK_CTRL17 = crate::Reg<peri_clk_ctrl17::PERI_CLK_CTRL17_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl17;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl18::R), [`W`](peri_clk_ctrl18::W)."]
pub type PERI_CLK_CTRL18 = crate::Reg<peri_clk_ctrl18::PERI_CLK_CTRL18_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl18;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl19::R), [`W`](peri_clk_ctrl19::W)."]
pub type PERI_CLK_CTRL19 = crate::Reg<peri_clk_ctrl19::PERI_CLK_CTRL19_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl19;
#[doc = "Reserved\n\nRead-write, reset value `0x0400_0000`. Fields: [`R`](peri_clk_ctrl110::R), [`W`](peri_clk_ctrl110::W)."]
pub type PERI_CLK_CTRL110 = crate::Reg<peri_clk_ctrl110::PERI_CLK_CTRL110_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl110;
#[doc = "Reserved\n\nRead-write, reset value `0x0400_0000`. Fields: [`R`](peri_clk_ctrl111::R), [`W`](peri_clk_ctrl111::W)."]
pub type PERI_CLK_CTRL111 = crate::Reg<peri_clk_ctrl111::PERI_CLK_CTRL111_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl111;
#[doc = "Reserved\n\nRead-write, reset value `0x0400_0000`. Fields: [`R`](peri_clk_ctrl112::R), [`W`](peri_clk_ctrl112::W)."]
pub type PERI_CLK_CTRL112 = crate::Reg<peri_clk_ctrl112::PERI_CLK_CTRL112_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl112;
#[doc = "Reserved\n\nRead-write, reset value `0x0400_0000`. Fields: [`R`](peri_clk_ctrl113::R), [`W`](peri_clk_ctrl113::W)."]
pub type PERI_CLK_CTRL113 = crate::Reg<peri_clk_ctrl113::PERI_CLK_CTRL113_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl113;
#[doc = "Reserved\n\nRead-write, reset value `0x0400_0000`. Fields: [`R`](peri_clk_ctrl114::R), [`W`](peri_clk_ctrl114::W)."]
pub type PERI_CLK_CTRL114 = crate::Reg<peri_clk_ctrl114::PERI_CLK_CTRL114_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl114;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl115::R), [`W`](peri_clk_ctrl115::W)."]
pub type PERI_CLK_CTRL115 = crate::Reg<peri_clk_ctrl115::PERI_CLK_CTRL115_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl115;
#[doc = "Reserved\n\nRead-write, reset value `0x0110_0008`. Fields: [`R`](peri_clk_ctrl116::R), [`W`](peri_clk_ctrl116::W)."]
pub type PERI_CLK_CTRL116 = crate::Reg<peri_clk_ctrl116::PERI_CLK_CTRL116_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl116;
#[doc = "Reserved\n\nRead-write, reset value `0x0001_0000`. Fields: [`R`](peri_clk_ctrl117::R), [`W`](peri_clk_ctrl117::W)."]
pub type PERI_CLK_CTRL117 = crate::Reg<peri_clk_ctrl117::PERI_CLK_CTRL117_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl117;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl118::R), [`W`](peri_clk_ctrl118::W)."]
pub type PERI_CLK_CTRL118 = crate::Reg<peri_clk_ctrl118::PERI_CLK_CTRL118_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl118;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl119::R), [`W`](peri_clk_ctrl119::W)."]
pub type PERI_CLK_CTRL119 = crate::Reg<peri_clk_ctrl119::PERI_CLK_CTRL119_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl119;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl120::R), [`W`](peri_clk_ctrl120::W)."]
pub type PERI_CLK_CTRL120 = crate::Reg<peri_clk_ctrl120::PERI_CLK_CTRL120_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl120;
#[doc = "Reserved\n\nRead-write, reset value `0xc900_0000`. Fields: [`R`](peri_clk_ctrl20::R), [`W`](peri_clk_ctrl20::W)."]
pub type PERI_CLK_CTRL20 = crate::Reg<peri_clk_ctrl20::PERI_CLK_CTRL20_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl20;
#[doc = "Reserved\n\nRead-write, reset value `0x5240_0000`. Fields: [`R`](peri_clk_ctrl21::R), [`W`](peri_clk_ctrl21::W)."]
pub type PERI_CLK_CTRL21 = crate::Reg<peri_clk_ctrl21::PERI_CLK_CTRL21_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl21;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl22::R), [`W`](peri_clk_ctrl22::W)."]
pub type PERI_CLK_CTRL22 = crate::Reg<peri_clk_ctrl22::PERI_CLK_CTRL22_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl22;
#[doc = "Reserved\n\nRead-write, reset value `0x08`. Fields: [`R`](peri_clk_ctrl23::R), [`W`](peri_clk_ctrl23::W)."]
pub type PERI_CLK_CTRL23 = crate::Reg<peri_clk_ctrl23::PERI_CLK_CTRL23_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl23;
#[doc = "Reserved\n\nRead-write, reset value `0x0404`. Fields: [`R`](peri_clk_ctrl24::R), [`W`](peri_clk_ctrl24::W)."]
pub type PERI_CLK_CTRL24 = crate::Reg<peri_clk_ctrl24::PERI_CLK_CTRL24_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl24;
#[doc = "Reserved\n\nRead-write, reset value `0x007f_c000`. Fields: [`R`](peri_clk_ctrl25::R), [`W`](peri_clk_ctrl25::W)."]
pub type PERI_CLK_CTRL25 = crate::Reg<peri_clk_ctrl25::PERI_CLK_CTRL25_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl25;
#[doc = "Reserved\n\nRead-write, reset value `0x0200`. Fields: [`R`](peri_clk_ctrl26::R), [`W`](peri_clk_ctrl26::W)."]
pub type PERI_CLK_CTRL26 = crate::Reg<peri_clk_ctrl26::PERI_CLK_CTRL26_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl26;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](peri_clk_ctrl27::R), [`W`](peri_clk_ctrl27::W)."]
pub type PERI_CLK_CTRL27 = crate::Reg<peri_clk_ctrl27::PERI_CLK_CTRL27_SPEC>;
#[doc = "Reserved"]
pub mod peri_clk_ctrl27;
#[doc = "Reserved\n\nRead-write, reset value `0x0007_ffff`. Fields: [`R`](clk_force_on_ctrl0::R), [`W`](clk_force_on_ctrl0::W)."]
pub type CLK_FORCE_ON_CTRL0 = crate::Reg<clk_force_on_ctrl0::CLK_FORCE_ON_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod clk_force_on_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](dpa_ctrl0::R), [`W`](dpa_ctrl0::W)."]
pub type DPA_CTRL0 = crate::Reg<dpa_ctrl0::DPA_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod dpa_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](ana_pll_ctrl0::R), [`W`](ana_pll_ctrl0::W)."]
pub type ANA_PLL_CTRL0 = crate::Reg<ana_pll_ctrl0::ANA_PLL_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod ana_pll_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0x0100`. Fields: [`R`](hp_rst_en0::R), [`W`](hp_rst_en0::W)."]
pub type HP_RST_EN0 = crate::Reg<hp_rst_en0::HP_RST_EN0_SPEC>;
#[doc = "Reserved"]
pub mod hp_rst_en0;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](hp_rst_en1::R), [`W`](hp_rst_en1::W)."]
pub type HP_RST_EN1 = crate::Reg<hp_rst_en1::HP_RST_EN1_SPEC>;
#[doc = "Reserved"]
pub mod hp_rst_en1;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](hp_rst_en2::R), [`W`](hp_rst_en2::W)."]
pub type HP_RST_EN2 = crate::Reg<hp_rst_en2::HP_RST_EN2_SPEC>;
#[doc = "Reserved"]
pub mod hp_rst_en2;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](hp_force_norst0::R), [`W`](hp_force_norst0::W)."]
pub type HP_FORCE_NORST0 = crate::Reg<hp_force_norst0::HP_FORCE_NORST0_SPEC>;
#[doc = "Reserved"]
pub mod hp_force_norst0;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](hp_force_norst1::R), [`W`](hp_force_norst1::W)."]
pub type HP_FORCE_NORST1 = crate::Reg<hp_force_norst1::HP_FORCE_NORST1_SPEC>;
#[doc = "Reserved"]
pub mod hp_force_norst1;
#[doc = "Reserved\n\nRead-write, reset value `0x1011`. Fields: [`R`](hpwdt_core0_rst_ctrl0::R), [`W`](hpwdt_core0_rst_ctrl0::W)."]
pub type HPWDT_CORE0_RST_CTRL0 = crate::Reg<hpwdt_core0_rst_ctrl0::HPWDT_CORE0_RST_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod hpwdt_core0_rst_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0x1011`. Fields: [`R`](hpwdt_core1_rst_ctrl0::R), [`W`](hpwdt_core1_rst_ctrl0::W)."]
pub type HPWDT_CORE1_RST_CTRL0 = crate::Reg<hpwdt_core1_rst_ctrl0::HPWDT_CORE1_RST_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod hpwdt_core1_rst_ctrl0;
#[doc = "CPU Source Frequency\n\nRead-only, reset value `0`. Fields: [`R`](cpu_src_freq0::R)."]
pub type CPU_SRC_FREQ0 = crate::Reg<cpu_src_freq0::CPU_SRC_FREQ0_SPEC>;
#[doc = "CPU Source Frequency"]
pub mod cpu_src_freq0;
#[doc = "CPU Clock Status\n\nRead-only, reset value `0`. Fields: [`R`](cpu_clk_status0::R)."]
pub type CPU_CLK_STATUS0 = crate::Reg<cpu_clk_status0::CPU_CLK_STATUS0_SPEC>;
#[doc = "CPU Clock Status"]
pub mod cpu_clk_status0;
#[doc = "Reserved\n\nRead-write, reset value `0x03ff_ffff`. Fields: [`R`](dbg_clk_ctrl0::R), [`W`](dbg_clk_ctrl0::W)."]
pub type DBG_CLK_CTRL0 = crate::Reg<dbg_clk_ctrl0::DBG_CLK_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod dbg_clk_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0x0303`. Fields: [`R`](dbg_clk_ctrl1::R), [`W`](dbg_clk_ctrl1::W)."]
pub type DBG_CLK_CTRL1 = crate::Reg<dbg_clk_ctrl1::DBG_CLK_CTRL1_SPEC>;
#[doc = "Reserved"]
pub mod dbg_clk_ctrl1;
#[doc = "Reserved\n\nRead-write, reset value `0x02`. Fields: [`R`](hpcore_wdt_reset_source0::R), [`W`](hpcore_wdt_reset_source0::W)."]
pub type HPCORE_WDT_RESET_SOURCE0 =
    crate::Reg<hpcore_wdt_reset_source0::HPCORE_WDT_RESET_SOURCE0_SPEC>;
#[doc = "Reserved"]
pub mod hpcore_wdt_reset_source0;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](axi_perf_mon_clkrst_ctrl0::R), [`W`](axi_perf_mon_clkrst_ctrl0::W)."]
pub type AXI_PERF_MON_CLKRST_CTRL0 =
    crate::Reg<axi_perf_mon_clkrst_ctrl0::AXI_PERF_MON_CLKRST_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod axi_perf_mon_clkrst_ctrl0;
#[doc = "Reserved\n\nRead-write, reset value `0x03`. Fields: [`R`](cpu_waiti_ctrl0::R), [`W`](cpu_waiti_ctrl0::W)."]
pub type CPU_WAITI_CTRL0 = crate::Reg<cpu_waiti_ctrl0::CPU_WAITI_CTRL0_SPEC>;
#[doc = "Reserved"]
pub mod cpu_waiti_ctrl0;
