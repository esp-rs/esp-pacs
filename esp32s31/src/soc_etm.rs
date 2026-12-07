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
    #[doc = "0x00 - Channel enable status register"]
    #[inline(always)]
    pub const fn ch_ena_ad0(self) -> CH_ENA_AD0 {
        unsafe { <CH_ENA_AD0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Channel enable set register"]
    #[inline(always)]
    pub const fn ch_ena_ad0_set(self) -> CH_ENA_AD0_SET {
        unsafe { <CH_ENA_AD0_SET>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Channel enable clear register"]
    #[inline(always)]
    pub const fn ch_ena_ad0_clr(self) -> CH_ENA_AD0_CLR {
        unsafe { <CH_ENA_AD0_CLR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Channel enable status register"]
    #[inline(always)]
    pub const fn ch_ena_ad1(self) -> CH_ENA_AD1 {
        unsafe { <CH_ENA_AD1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Channel enable set register"]
    #[inline(always)]
    pub const fn ch_ena_ad1_set(self) -> CH_ENA_AD1_SET {
        unsafe { <CH_ENA_AD1_SET>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Channel enable clear register"]
    #[inline(always)]
    pub const fn ch_ena_ad1_clr(self) -> CH_ENA_AD1_CLR {
        unsafe { <CH_ENA_AD1_CLR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18..0x1a8 - Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 50][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(24 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x18..0x1a8 - Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(24), 8, 50) }
    }
    #[doc = "0x1a8 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st0(self) -> EVT_ST0 {
        unsafe { <EVT_ST0>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st0_clr(self) -> EVT_ST0_CLR {
        unsafe { <EVT_ST0_CLR>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st1(self) -> EVT_ST1 {
        unsafe { <EVT_ST1>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st1_clr(self) -> EVT_ST1_CLR {
        unsafe { <EVT_ST1_CLR>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st2(self) -> EVT_ST2 {
        unsafe { <EVT_ST2>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st2_clr(self) -> EVT_ST2_CLR {
        unsafe { <EVT_ST2_CLR>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st3(self) -> EVT_ST3 {
        unsafe { <EVT_ST3>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st3_clr(self) -> EVT_ST3_CLR {
        unsafe { <EVT_ST3_CLR>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st4(self) -> EVT_ST4 {
        unsafe { <EVT_ST4>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st4_clr(self) -> EVT_ST4_CLR {
        unsafe { <EVT_ST4_CLR>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st5(self) -> EVT_ST5 {
        unsafe { <EVT_ST5>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st5_clr(self) -> EVT_ST5_CLR {
        unsafe { <EVT_ST5_CLR>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st6(self) -> EVT_ST6 {
        unsafe { <EVT_ST6>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st6_clr(self) -> EVT_ST6_CLR {
        unsafe { <EVT_ST6_CLR>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st7(self) -> EVT_ST7 {
        unsafe { <EVT_ST7>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st7_clr(self) -> EVT_ST7_CLR {
        unsafe { <EVT_ST7_CLR>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st8(self) -> EVT_ST8 {
        unsafe { <EVT_ST8>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st8_clr(self) -> EVT_ST8_CLR {
        unsafe { <EVT_ST8_CLR>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st9(self) -> EVT_ST9 {
        unsafe { <EVT_ST9>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st9_clr(self) -> EVT_ST9_CLR {
        unsafe { <EVT_ST9_CLR>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st10(self) -> EVT_ST10 {
        unsafe { <EVT_ST10>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st10_clr(self) -> EVT_ST10_CLR {
        unsafe { <EVT_ST10_CLR>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st11(self) -> EVT_ST11 {
        unsafe { <EVT_ST11>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st11_clr(self) -> EVT_ST11_CLR {
        unsafe { <EVT_ST11_CLR>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - Events trigger status register"]
    #[inline(always)]
    pub const fn evt_st12(self) -> EVT_ST12 {
        unsafe { <EVT_ST12>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - Events trigger status clear register"]
    #[inline(always)]
    pub const fn evt_st12_clr(self) -> EVT_ST12_CLR {
        unsafe { <EVT_ST12_CLR>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st0(self) -> TASK_ST0 {
        unsafe { <TASK_ST0>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st0_clr(self) -> TASK_ST0_CLR {
        unsafe { <TASK_ST0_CLR>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st1(self) -> TASK_ST1 {
        unsafe { <TASK_ST1>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st1_clr(self) -> TASK_ST1_CLR {
        unsafe { <TASK_ST1_CLR>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st2(self) -> TASK_ST2 {
        unsafe { <TASK_ST2>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x224 - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st2_clr(self) -> TASK_ST2_CLR {
        unsafe { <TASK_ST2_CLR>::from_ptr(self.ptr.wrapping_add(548).cast()) }
    }
    #[doc = "0x228 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st3(self) -> TASK_ST3 {
        unsafe { <TASK_ST3>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st3_clr(self) -> TASK_ST3_CLR {
        unsafe { <TASK_ST3_CLR>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st4(self) -> TASK_ST4 {
        unsafe { <TASK_ST4>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st4_clr(self) -> TASK_ST4_CLR {
        unsafe { <TASK_ST4_CLR>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st5(self) -> TASK_ST5 {
        unsafe { <TASK_ST5>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st5_clr(self) -> TASK_ST5_CLR {
        unsafe { <TASK_ST5_CLR>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x240 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st6(self) -> TASK_ST6 {
        unsafe { <TASK_ST6>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x244 - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st6_clr(self) -> TASK_ST6_CLR {
        unsafe { <TASK_ST6_CLR>::from_ptr(self.ptr.wrapping_add(580).cast()) }
    }
    #[doc = "0x248 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st7(self) -> TASK_ST7 {
        unsafe { <TASK_ST7>::from_ptr(self.ptr.wrapping_add(584).cast()) }
    }
    #[doc = "0x24c - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st7_clr(self) -> TASK_ST7_CLR {
        unsafe { <TASK_ST7_CLR>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st8(self) -> TASK_ST8 {
        unsafe { <TASK_ST8>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st8_clr(self) -> TASK_ST8_CLR {
        unsafe { <TASK_ST8_CLR>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x258 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st9(self) -> TASK_ST9 {
        unsafe { <TASK_ST9>::from_ptr(self.ptr.wrapping_add(600).cast()) }
    }
    #[doc = "0x25c - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st9_clr(self) -> TASK_ST9_CLR {
        unsafe { <TASK_ST9_CLR>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st10(self) -> TASK_ST10 {
        unsafe { <TASK_ST10>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st10_clr(self) -> TASK_ST10_CLR {
        unsafe { <TASK_ST10_CLR>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x268 - Tasks trigger status register"]
    #[inline(always)]
    pub const fn task_st11(self) -> TASK_ST11 {
        unsafe { <TASK_ST11>::from_ptr(self.ptr.wrapping_add(616).cast()) }
    }
    #[doc = "0x26c - Tasks trigger status clear register"]
    #[inline(always)]
    pub const fn task_st11_clr(self) -> TASK_ST11_CLR {
        unsafe { <TASK_ST11_CLR>::from_ptr(self.ptr.wrapping_add(620).cast()) }
    }
    #[doc = "0x270 - ETM clock enable register"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - ETM date register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
}
#[doc = "Channel enable status register\n\nRead-write, reset value `0`. Fields: [`R`](ch_ena_ad0::R), [`W`](ch_ena_ad0::W)."]
pub type CH_ENA_AD0 = crate::Reg<ch_ena_ad0::CH_ENA_AD0_SPEC>;
#[doc = "Channel enable status register"]
pub mod ch_ena_ad0;
#[doc = "Channel enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad0_set::W)."]
pub type CH_ENA_AD0_SET = crate::Reg<ch_ena_ad0_set::CH_ENA_AD0_SET_SPEC>;
#[doc = "Channel enable set register"]
pub mod ch_ena_ad0_set;
#[doc = "Channel enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad0_clr::W)."]
pub type CH_ENA_AD0_CLR = crate::Reg<ch_ena_ad0_clr::CH_ENA_AD0_CLR_SPEC>;
#[doc = "Channel enable clear register"]
pub mod ch_ena_ad0_clr;
#[doc = "Channel enable status register\n\nRead-write, reset value `0`. Fields: [`R`](ch_ena_ad1::R), [`W`](ch_ena_ad1::W)."]
pub type CH_ENA_AD1 = crate::Reg<ch_ena_ad1::CH_ENA_AD1_SPEC>;
#[doc = "Channel enable status register"]
pub mod ch_ena_ad1;
#[doc = "Channel enable set register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad1_set::W)."]
pub type CH_ENA_AD1_SET = crate::Reg<ch_ena_ad1_set::CH_ENA_AD1_SET_SPEC>;
#[doc = "Channel enable set register"]
pub mod ch_ena_ad1_set;
#[doc = "Channel enable clear register\n\nWrite-only, reset value `0`. Fields: [`W`](ch_ena_ad1_clr::W)."]
pub type CH_ENA_AD1_CLR = crate::Reg<ch_ena_ad1_clr::CH_ENA_AD1_CLR_SPEC>;
#[doc = "Channel enable clear register"]
pub mod ch_ena_ad1_clr;
#[doc = "Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
pub use self::ch::CH;
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing CH*_EVT_ID, CH*_TASK_ID"]
pub mod ch;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st0::R), [`W`](evt_st0::W)."]
pub type EVT_ST0 = crate::Reg<evt_st0::EVT_ST0_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st0;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st0_clr::W)."]
pub type EVT_ST0_CLR = crate::Reg<evt_st0_clr::EVT_ST0_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st0_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st1::R), [`W`](evt_st1::W)."]
pub type EVT_ST1 = crate::Reg<evt_st1::EVT_ST1_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st1;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st1_clr::W)."]
pub type EVT_ST1_CLR = crate::Reg<evt_st1_clr::EVT_ST1_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st1_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st2::R), [`W`](evt_st2::W)."]
pub type EVT_ST2 = crate::Reg<evt_st2::EVT_ST2_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st2;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st2_clr::W)."]
pub type EVT_ST2_CLR = crate::Reg<evt_st2_clr::EVT_ST2_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st2_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st3::R), [`W`](evt_st3::W)."]
pub type EVT_ST3 = crate::Reg<evt_st3::EVT_ST3_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st3;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st3_clr::W)."]
pub type EVT_ST3_CLR = crate::Reg<evt_st3_clr::EVT_ST3_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st3_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st4::R), [`W`](evt_st4::W)."]
pub type EVT_ST4 = crate::Reg<evt_st4::EVT_ST4_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st4;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st4_clr::W)."]
pub type EVT_ST4_CLR = crate::Reg<evt_st4_clr::EVT_ST4_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st4_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st5::R), [`W`](evt_st5::W)."]
pub type EVT_ST5 = crate::Reg<evt_st5::EVT_ST5_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st5;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st5_clr::W)."]
pub type EVT_ST5_CLR = crate::Reg<evt_st5_clr::EVT_ST5_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st5_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st6::R), [`W`](evt_st6::W)."]
pub type EVT_ST6 = crate::Reg<evt_st6::EVT_ST6_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st6;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st6_clr::W)."]
pub type EVT_ST6_CLR = crate::Reg<evt_st6_clr::EVT_ST6_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st6_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st7::R), [`W`](evt_st7::W)."]
pub type EVT_ST7 = crate::Reg<evt_st7::EVT_ST7_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st7;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st7_clr::W)."]
pub type EVT_ST7_CLR = crate::Reg<evt_st7_clr::EVT_ST7_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st7_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st8::R), [`W`](evt_st8::W)."]
pub type EVT_ST8 = crate::Reg<evt_st8::EVT_ST8_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st8;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st8_clr::W)."]
pub type EVT_ST8_CLR = crate::Reg<evt_st8_clr::EVT_ST8_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st8_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st9::R), [`W`](evt_st9::W)."]
pub type EVT_ST9 = crate::Reg<evt_st9::EVT_ST9_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st9;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st9_clr::W)."]
pub type EVT_ST9_CLR = crate::Reg<evt_st9_clr::EVT_ST9_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st9_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st10::R), [`W`](evt_st10::W)."]
pub type EVT_ST10 = crate::Reg<evt_st10::EVT_ST10_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st10;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st10_clr::W)."]
pub type EVT_ST10_CLR = crate::Reg<evt_st10_clr::EVT_ST10_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st10_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st11::R), [`W`](evt_st11::W)."]
pub type EVT_ST11 = crate::Reg<evt_st11::EVT_ST11_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st11;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st11_clr::W)."]
pub type EVT_ST11_CLR = crate::Reg<evt_st11_clr::EVT_ST11_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st11_clr;
#[doc = "Events trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](evt_st12::R), [`W`](evt_st12::W)."]
pub type EVT_ST12 = crate::Reg<evt_st12::EVT_ST12_SPEC>;
#[doc = "Events trigger status register"]
pub mod evt_st12;
#[doc = "Events trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](evt_st12_clr::W)."]
pub type EVT_ST12_CLR = crate::Reg<evt_st12_clr::EVT_ST12_CLR_SPEC>;
#[doc = "Events trigger status clear register"]
pub mod evt_st12_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st0::R), [`W`](task_st0::W)."]
pub type TASK_ST0 = crate::Reg<task_st0::TASK_ST0_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st0;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st0_clr::W)."]
pub type TASK_ST0_CLR = crate::Reg<task_st0_clr::TASK_ST0_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st0_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st1::R), [`W`](task_st1::W)."]
pub type TASK_ST1 = crate::Reg<task_st1::TASK_ST1_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st1;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st1_clr::W)."]
pub type TASK_ST1_CLR = crate::Reg<task_st1_clr::TASK_ST1_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st1_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st2::R), [`W`](task_st2::W)."]
pub type TASK_ST2 = crate::Reg<task_st2::TASK_ST2_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st2;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st2_clr::W)."]
pub type TASK_ST2_CLR = crate::Reg<task_st2_clr::TASK_ST2_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st2_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st3::R), [`W`](task_st3::W)."]
pub type TASK_ST3 = crate::Reg<task_st3::TASK_ST3_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st3;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st3_clr::W)."]
pub type TASK_ST3_CLR = crate::Reg<task_st3_clr::TASK_ST3_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st3_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st4::R), [`W`](task_st4::W)."]
pub type TASK_ST4 = crate::Reg<task_st4::TASK_ST4_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st4;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st4_clr::W)."]
pub type TASK_ST4_CLR = crate::Reg<task_st4_clr::TASK_ST4_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st4_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st5::R), [`W`](task_st5::W)."]
pub type TASK_ST5 = crate::Reg<task_st5::TASK_ST5_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st5;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st5_clr::W)."]
pub type TASK_ST5_CLR = crate::Reg<task_st5_clr::TASK_ST5_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st5_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st6::R), [`W`](task_st6::W)."]
pub type TASK_ST6 = crate::Reg<task_st6::TASK_ST6_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st6;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st6_clr::W)."]
pub type TASK_ST6_CLR = crate::Reg<task_st6_clr::TASK_ST6_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st6_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st7::R), [`W`](task_st7::W)."]
pub type TASK_ST7 = crate::Reg<task_st7::TASK_ST7_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st7;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st7_clr::W)."]
pub type TASK_ST7_CLR = crate::Reg<task_st7_clr::TASK_ST7_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st7_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st8::R), [`W`](task_st8::W)."]
pub type TASK_ST8 = crate::Reg<task_st8::TASK_ST8_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st8;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st8_clr::W)."]
pub type TASK_ST8_CLR = crate::Reg<task_st8_clr::TASK_ST8_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st8_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st9::R), [`W`](task_st9::W)."]
pub type TASK_ST9 = crate::Reg<task_st9::TASK_ST9_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st9;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st9_clr::W)."]
pub type TASK_ST9_CLR = crate::Reg<task_st9_clr::TASK_ST9_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st9_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st10::R), [`W`](task_st10::W)."]
pub type TASK_ST10 = crate::Reg<task_st10::TASK_ST10_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st10;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st10_clr::W)."]
pub type TASK_ST10_CLR = crate::Reg<task_st10_clr::TASK_ST10_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st10_clr;
#[doc = "Tasks trigger status register\n\nRead-write, reset value `0`. Fields: [`R`](task_st11::R), [`W`](task_st11::W)."]
pub type TASK_ST11 = crate::Reg<task_st11::TASK_ST11_SPEC>;
#[doc = "Tasks trigger status register"]
pub mod task_st11;
#[doc = "Tasks trigger status clear register\n\nWrite-only, reset value `0`. Fields: [`W`](task_st11_clr::W)."]
pub type TASK_ST11_CLR = crate::Reg<task_st11_clr::TASK_ST11_CLR_SPEC>;
#[doc = "Tasks trigger status clear register"]
pub mod task_st11_clr;
#[doc = "ETM clock enable register\n\nRead-write, reset value `0`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "ETM clock enable register"]
pub mod clk_en;
#[doc = "ETM date register\n\nRead-write, reset value `0x0250_1240`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "ETM date register"]
pub mod date;
