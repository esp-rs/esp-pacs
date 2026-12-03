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
    #[doc = "0x00 - GPIO bit select register"]
    #[inline(always)]
    pub const fn bt_select(self) -> BT_SELECT {
        unsafe { <BT_SELECT>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - GPIO output register for GPIO0-31"]
    #[inline(always)]
    pub const fn out(self) -> OUT {
        unsafe { <OUT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - GPIO output set register for GPIO0-31"]
    #[inline(always)]
    pub const fn out_w1ts(self) -> OUT_W1TS {
        unsafe { <OUT_W1TS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - GPIO output clear register for GPIO0-31"]
    #[inline(always)]
    pub const fn out_w1tc(self) -> OUT_W1TC {
        unsafe { <OUT_W1TC>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - GPIO output register for GPIO32-56"]
    #[inline(always)]
    pub const fn out1(self) -> OUT1 {
        unsafe { <OUT1>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - GPIO output set register for GPIO32-56"]
    #[inline(always)]
    pub const fn out1_w1ts(self) -> OUT1_W1TS {
        unsafe { <OUT1_W1TS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - GPIO output clear register for GPIO32-56"]
    #[inline(always)]
    pub const fn out1_w1tc(self) -> OUT1_W1TC {
        unsafe { <OUT1_W1TC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x20 - GPIO output enable register for GPIO0-31"]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - GPIO output enable set register for GPIO0-31"]
    #[inline(always)]
    pub const fn enable_w1ts(self) -> ENABLE_W1TS {
        unsafe { <ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - GPIO output enable clear register for GPIO0-31"]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - GPIO output enable register for GPIO32-56"]
    #[inline(always)]
    pub const fn enable1(self) -> ENABLE1 {
        unsafe { <ENABLE1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - GPIO output enable set register for GPIO32-56"]
    #[inline(always)]
    pub const fn enable1_w1ts(self) -> ENABLE1_W1TS {
        unsafe { <ENABLE1_W1TS>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - GPIO output enable clear register for GPIO32-56"]
    #[inline(always)]
    pub const fn enable1_w1tc(self) -> ENABLE1_W1TC {
        unsafe { <ENABLE1_W1TC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - pad strapping register"]
    #[inline(always)]
    pub const fn strap(self) -> STRAP {
        unsafe { <STRAP>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - GPIO input register for GPIO0-31"]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - GPIO input register for GPIO32-56"]
    #[inline(always)]
    pub const fn in1(self) -> IN1 {
        unsafe { <IN1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - GPIO interrupt status register for GPIO0-31"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - GPIO interrupt status set register for GPIO0-31"]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - GPIO interrupt status clear register for GPIO0-31"]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - GPIO interrupt status register for GPIO32-56"]
    #[inline(always)]
    pub const fn status1(self) -> STATUS1 {
        unsafe { <STATUS1>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - GPIO interrupt status set register for GPIO32-56"]
    #[inline(always)]
    pub const fn status1_w1ts(self) -> STATUS1_W1TS {
        unsafe { <STATUS1_W1TS>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - GPIO interrupt status clear register for GPIO32-56"]
    #[inline(always)]
    pub const fn status1_w1tc(self) -> STATUS1_W1TC {
        unsafe { <STATUS1_W1TC>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - GPIO interrupt 0 status register for GPIO0-31"]
    #[inline(always)]
    pub const fn intr_0(self) -> INTR_0 {
        unsafe { <INTR_0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - GPIO interrupt 0 status register for GPIO32-56"]
    #[inline(always)]
    pub const fn intr1_0(self) -> INTR1_0 {
        unsafe { <INTR1_0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - GPIO interrupt 1 status register for GPIO0-31"]
    #[inline(always)]
    pub const fn intr_1(self) -> INTR_1 {
        unsafe { <INTR_1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - GPIO interrupt 1 status register for GPIO32-56"]
    #[inline(always)]
    pub const fn intr1_1(self) -> INTR1_1 {
        unsafe { <INTR1_1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - GPIO interrupt source register for GPIO0-31"]
    #[inline(always)]
    pub const fn status_next(self) -> STATUS_NEXT {
        unsafe { <STATUS_NEXT>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - GPIO interrupt source register for GPIO32-56"]
    #[inline(always)]
    pub const fn status_next1(self) -> STATUS_NEXT1 {
        unsafe { <STATUS_NEXT1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74..0x158 - GPIO pin configuration register"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 57][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(116 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x74..0x158 - GPIO pin configuration register"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(116), 4, 57) }
    }
    #[doc = "0x15c..0x558 - GPIO input function configuration register"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `FUNC1_IN_SEL_CFG` register.</div>"]
    #[inline(always)]
    pub const fn func_in_sel_cfg(self, n: usize) -> FUNC_IN_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 255][n];
        unsafe { <FUNC_IN_SEL_CFG>::from_ptr(self.ptr.wrapping_add(348 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x15c..0x558 - GPIO input function configuration register"]
    #[inline(always)]
    pub fn func_in_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_IN_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(348), 4, 255) }
    }
    #[doc = "0x558..0x63c - GPIO output function select register"]
    #[inline(always)]
    pub const fn func_out_sel_cfg(self, n: usize) -> FUNC_OUT_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 57][n];
        unsafe { <FUNC_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(1368 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x558..0x63c - GPIO output function select register"]
    #[inline(always)]
    pub fn func_out_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_OUT_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1368), 4, 57) }
    }
    #[doc = "0x63c - GPIO interrupt 2 status register for GPIO0-31"]
    #[inline(always)]
    pub const fn intr_2(self) -> INTR_2 {
        unsafe { <INTR_2>::from_ptr(self.ptr.wrapping_add(1596).cast()) }
    }
    #[doc = "0x640 - GPIO interrupt 2 status register for GPIO32-56"]
    #[inline(always)]
    pub const fn intr1_2(self) -> INTR1_2 {
        unsafe { <INTR1_2>::from_ptr(self.ptr.wrapping_add(1600).cast()) }
    }
    #[doc = "0x644 - GPIO interrupt 3 status register for GPIO0-31"]
    #[inline(always)]
    pub const fn intr_3(self) -> INTR_3 {
        unsafe { <INTR_3>::from_ptr(self.ptr.wrapping_add(1604).cast()) }
    }
    #[doc = "0x648 - GPIO interrupt 3 status register for GPIO32-56"]
    #[inline(always)]
    pub const fn intr1_3(self) -> INTR1_3 {
        unsafe { <INTR1_3>::from_ptr(self.ptr.wrapping_add(1608).cast()) }
    }
    #[doc = "0x64c - GPIO clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1612).cast()) }
    }
    #[doc = "0x700 - analog comparator interrupt raw"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(1792).cast()) }
    }
    #[doc = "0x704 - analog comparator interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(1796).cast()) }
    }
    #[doc = "0x708 - analog comparator interrupt enable"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(1800).cast()) }
    }
    #[doc = "0x70c - analog comparator interrupt clear"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(1804).cast()) }
    }
    #[doc = "0x710 - GPIO analog comparator zero detect filter count"]
    #[inline(always)]
    pub const fn zero_det0_filter_cnt(self) -> ZERO_DET0_FILTER_CNT {
        unsafe { <ZERO_DET0_FILTER_CNT>::from_ptr(self.ptr.wrapping_add(1808).cast()) }
    }
    #[doc = "0x714 - GPIO analog comparator zero detect filter count"]
    #[inline(always)]
    pub const fn zero_det1_filter_cnt(self) -> ZERO_DET1_FILTER_CNT {
        unsafe { <ZERO_DET1_FILTER_CNT>::from_ptr(self.ptr.wrapping_add(1812).cast()) }
    }
    #[doc = "0x718 - High speed sdio pad bist send sequence"]
    #[inline(always)]
    pub const fn send_seq(self) -> SEND_SEQ {
        unsafe { <SEND_SEQ>::from_ptr(self.ptr.wrapping_add(1816).cast()) }
    }
    #[doc = "0x71c - High speed sdio pad bist recive sequence"]
    #[inline(always)]
    pub const fn recive_seq(self) -> RECIVE_SEQ {
        unsafe { <RECIVE_SEQ>::from_ptr(self.ptr.wrapping_add(1820).cast()) }
    }
    #[doc = "0x720 - High speed sdio pad bist in pad sel"]
    #[inline(always)]
    pub const fn bistin_sel(self) -> BISTIN_SEL {
        unsafe { <BISTIN_SEL>::from_ptr(self.ptr.wrapping_add(1824).cast()) }
    }
    #[doc = "0x724 - High speed sdio pad bist control"]
    #[inline(always)]
    pub const fn bist_ctrl(self) -> BIST_CTRL {
        unsafe { <BIST_CTRL>::from_ptr(self.ptr.wrapping_add(1828).cast()) }
    }
    #[doc = "0x7fc - GPIO version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(2044).cast()) }
    }
}
#[doc = "GPIO bit select register\n\nRead-write, reset value `0`. Fields: [`R`](bt_select::R), [`W`](bt_select::W)."]
pub type BT_SELECT = crate::Reg<bt_select::BT_SELECT_SPEC>;
#[doc = "GPIO bit select register"]
pub mod bt_select;
#[doc = "GPIO output register for GPIO0-31\n\nRead-write, reset value `0`. Fields: [`R`](out::R), [`W`](out::W)."]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = "GPIO output register for GPIO0-31"]
pub mod out;
#[doc = "GPIO output set register for GPIO0-31\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1ts::W)."]
pub type OUT_W1TS = crate::Reg<out_w1ts::OUT_W1TS_SPEC>;
#[doc = "GPIO output set register for GPIO0-31"]
pub mod out_w1ts;
#[doc = "GPIO output clear register for GPIO0-31\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1tc::W)."]
pub type OUT_W1TC = crate::Reg<out_w1tc::OUT_W1TC_SPEC>;
#[doc = "GPIO output clear register for GPIO0-31"]
pub mod out_w1tc;
#[doc = "GPIO output register for GPIO32-56\n\nRead-write, reset value `0`. Fields: [`R`](out1::R), [`W`](out1::W)."]
pub type OUT1 = crate::Reg<out1::OUT1_SPEC>;
#[doc = "GPIO output register for GPIO32-56"]
pub mod out1;
#[doc = "GPIO output set register for GPIO32-56\n\nWrite-only, reset value `0`. Fields: [`W`](out1_w1ts::W)."]
pub type OUT1_W1TS = crate::Reg<out1_w1ts::OUT1_W1TS_SPEC>;
#[doc = "GPIO output set register for GPIO32-56"]
pub mod out1_w1ts;
#[doc = "GPIO output clear register for GPIO32-56\n\nWrite-only, reset value `0`. Fields: [`W`](out1_w1tc::W)."]
pub type OUT1_W1TC = crate::Reg<out1_w1tc::OUT1_W1TC_SPEC>;
#[doc = "GPIO output clear register for GPIO32-56"]
pub mod out1_w1tc;
#[doc = "GPIO output enable register for GPIO0-31\n\nRead-write, reset value `0`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = "GPIO output enable register for GPIO0-31"]
pub mod enable;
#[doc = "GPIO output enable set register for GPIO0-31\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1ts::W)."]
pub type ENABLE_W1TS = crate::Reg<enable_w1ts::ENABLE_W1TS_SPEC>;
#[doc = "GPIO output enable set register for GPIO0-31"]
pub mod enable_w1ts;
#[doc = "GPIO output enable clear register for GPIO0-31\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = "GPIO output enable clear register for GPIO0-31"]
pub mod enable_w1tc;
#[doc = "GPIO output enable register for GPIO32-56\n\nRead-write, reset value `0`. Fields: [`R`](enable1::R), [`W`](enable1::W)."]
pub type ENABLE1 = crate::Reg<enable1::ENABLE1_SPEC>;
#[doc = "GPIO output enable register for GPIO32-56"]
pub mod enable1;
#[doc = "GPIO output enable set register for GPIO32-56\n\nWrite-only, reset value `0`. Fields: [`W`](enable1_w1ts::W)."]
pub type ENABLE1_W1TS = crate::Reg<enable1_w1ts::ENABLE1_W1TS_SPEC>;
#[doc = "GPIO output enable set register for GPIO32-56"]
pub mod enable1_w1ts;
#[doc = "GPIO output enable clear register for GPIO32-56\n\nWrite-only, reset value `0`. Fields: [`W`](enable1_w1tc::W)."]
pub type ENABLE1_W1TC = crate::Reg<enable1_w1tc::ENABLE1_W1TC_SPEC>;
#[doc = "GPIO output enable clear register for GPIO32-56"]
pub mod enable1_w1tc;
#[doc = "pad strapping register\n\nRead-only, reset value `0`. Fields: [`R`](strap::R)."]
pub type STRAP = crate::Reg<strap::STRAP_SPEC>;
#[doc = "pad strapping register"]
pub mod strap;
#[doc = "GPIO input register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "GPIO input register for GPIO0-31"]
pub mod in_;
#[doc = "GPIO input register for GPIO32-56\n\nRead-only, reset value `0`. Fields: [`R`](in1::R)."]
pub type IN1 = crate::Reg<in1::IN1_SPEC>;
#[doc = "GPIO input register for GPIO32-56"]
pub mod in1;
#[doc = "GPIO interrupt status register for GPIO0-31\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "GPIO interrupt status register for GPIO0-31"]
pub mod status;
#[doc = "GPIO interrupt status set register for GPIO0-31\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = "GPIO interrupt status set register for GPIO0-31"]
pub mod status_w1ts;
#[doc = "GPIO interrupt status clear register for GPIO0-31\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = "GPIO interrupt status clear register for GPIO0-31"]
pub mod status_w1tc;
#[doc = "GPIO interrupt status register for GPIO32-56\n\nRead-write, reset value `0`. Fields: [`R`](status1::R), [`W`](status1::W)."]
pub type STATUS1 = crate::Reg<status1::STATUS1_SPEC>;
#[doc = "GPIO interrupt status register for GPIO32-56"]
pub mod status1;
#[doc = "GPIO interrupt status set register for GPIO32-56\n\nWrite-only, reset value `0`. Fields: [`W`](status1_w1ts::W)."]
pub type STATUS1_W1TS = crate::Reg<status1_w1ts::STATUS1_W1TS_SPEC>;
#[doc = "GPIO interrupt status set register for GPIO32-56"]
pub mod status1_w1ts;
#[doc = "GPIO interrupt status clear register for GPIO32-56\n\nWrite-only, reset value `0`. Fields: [`W`](status1_w1tc::W)."]
pub type STATUS1_W1TC = crate::Reg<status1_w1tc::STATUS1_W1TC_SPEC>;
#[doc = "GPIO interrupt status clear register for GPIO32-56"]
pub mod status1_w1tc;
#[doc = "GPIO interrupt 0 status register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](intr_0::R)."]
pub type INTR_0 = crate::Reg<intr_0::INTR_0_SPEC>;
#[doc = "GPIO interrupt 0 status register for GPIO0-31"]
pub mod intr_0;
#[doc = "GPIO interrupt 0 status register for GPIO32-56\n\nRead-only, reset value `0`. Fields: [`R`](intr1_0::R)."]
pub type INTR1_0 = crate::Reg<intr1_0::INTR1_0_SPEC>;
#[doc = "GPIO interrupt 0 status register for GPIO32-56"]
pub mod intr1_0;
#[doc = "GPIO interrupt 1 status register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](intr_1::R)."]
pub type INTR_1 = crate::Reg<intr_1::INTR_1_SPEC>;
#[doc = "GPIO interrupt 1 status register for GPIO0-31"]
pub mod intr_1;
#[doc = "GPIO interrupt 1 status register for GPIO32-56\n\nRead-only, reset value `0`. Fields: [`R`](intr1_1::R)."]
pub type INTR1_1 = crate::Reg<intr1_1::INTR1_1_SPEC>;
#[doc = "GPIO interrupt 1 status register for GPIO32-56"]
pub mod intr1_1;
#[doc = "GPIO interrupt source register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](status_next::R)."]
pub type STATUS_NEXT = crate::Reg<status_next::STATUS_NEXT_SPEC>;
#[doc = "GPIO interrupt source register for GPIO0-31"]
pub mod status_next;
#[doc = "GPIO interrupt source register for GPIO32-56\n\nRead-only, reset value `0`. Fields: [`R`](status_next1::R)."]
pub type STATUS_NEXT1 = crate::Reg<status_next1::STATUS_NEXT1_SPEC>;
#[doc = "GPIO interrupt source register for GPIO32-56"]
pub mod status_next1;
#[doc = "GPIO pin configuration register\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "GPIO pin configuration register"]
pub mod pin;
#[doc = "GPIO input function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](func_in_sel_cfg::R), [`W`](func_in_sel_cfg::W)."]
pub type FUNC_IN_SEL_CFG = crate::Reg<func_in_sel_cfg::FUNC_IN_SEL_CFG_SPEC>;
#[doc = "GPIO input function configuration register"]
pub mod func_in_sel_cfg;
#[doc = "GPIO output function select register\n\nRead-write, reset value `0x0100`. Fields: [`R`](func_out_sel_cfg::R), [`W`](func_out_sel_cfg::W)."]
pub type FUNC_OUT_SEL_CFG = crate::Reg<func_out_sel_cfg::FUNC_OUT_SEL_CFG_SPEC>;
#[doc = "GPIO output function select register"]
pub mod func_out_sel_cfg;
#[doc = "GPIO interrupt 2 status register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](intr_2::R)."]
pub type INTR_2 = crate::Reg<intr_2::INTR_2_SPEC>;
#[doc = "GPIO interrupt 2 status register for GPIO0-31"]
pub mod intr_2;
#[doc = "GPIO interrupt 2 status register for GPIO32-56\n\nRead-only, reset value `0`. Fields: [`R`](intr1_2::R)."]
pub type INTR1_2 = crate::Reg<intr1_2::INTR1_2_SPEC>;
#[doc = "GPIO interrupt 2 status register for GPIO32-56"]
pub mod intr1_2;
#[doc = "GPIO interrupt 3 status register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](intr_3::R)."]
pub type INTR_3 = crate::Reg<intr_3::INTR_3_SPEC>;
#[doc = "GPIO interrupt 3 status register for GPIO0-31"]
pub mod intr_3;
#[doc = "GPIO interrupt 3 status register for GPIO32-56\n\nRead-only, reset value `0`. Fields: [`R`](intr1_3::R)."]
pub type INTR1_3 = crate::Reg<intr1_3::INTR1_3_SPEC>;
#[doc = "GPIO interrupt 3 status register for GPIO32-56"]
pub mod intr1_3;
#[doc = "GPIO clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "GPIO clock gate register"]
pub mod clock_gate;
#[doc = "analog comparator interrupt raw\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "analog comparator interrupt raw"]
pub mod int_raw;
#[doc = "analog comparator interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "analog comparator interrupt status"]
pub mod int_st;
#[doc = "analog comparator interrupt enable\n\nRead-write, reset value `0xff`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "analog comparator interrupt enable"]
pub mod int_ena;
#[doc = "analog comparator interrupt clear\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "analog comparator interrupt clear"]
pub mod int_clr;
#[doc = "GPIO analog comparator zero detect filter count\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](zero_det0_filter_cnt::R), [`W`](zero_det0_filter_cnt::W)."]
pub type ZERO_DET0_FILTER_CNT = crate::Reg<zero_det0_filter_cnt::ZERO_DET0_FILTER_CNT_SPEC>;
#[doc = "GPIO analog comparator zero detect filter count"]
pub mod zero_det0_filter_cnt;
#[doc = "GPIO analog comparator zero detect filter count\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](zero_det1_filter_cnt::R), [`W`](zero_det1_filter_cnt::W)."]
pub type ZERO_DET1_FILTER_CNT = crate::Reg<zero_det1_filter_cnt::ZERO_DET1_FILTER_CNT_SPEC>;
#[doc = "GPIO analog comparator zero detect filter count"]
pub mod zero_det1_filter_cnt;
#[doc = "High speed sdio pad bist send sequence\n\nRead-write, reset value `0x1234_5678`. Fields: [`R`](send_seq::R), [`W`](send_seq::W)."]
pub type SEND_SEQ = crate::Reg<send_seq::SEND_SEQ_SPEC>;
#[doc = "High speed sdio pad bist send sequence"]
pub mod send_seq;
#[doc = "High speed sdio pad bist recive sequence\n\nRead-only, reset value `0`. Fields: [`R`](recive_seq::R)."]
pub type RECIVE_SEQ = crate::Reg<recive_seq::RECIVE_SEQ_SPEC>;
#[doc = "High speed sdio pad bist recive sequence"]
pub mod recive_seq;
#[doc = "High speed sdio pad bist in pad sel\n\nRead-write, reset value `0x0f`. Fields: [`R`](bistin_sel::R), [`W`](bistin_sel::W)."]
pub type BISTIN_SEL = crate::Reg<bistin_sel::BISTIN_SEL_SPEC>;
#[doc = "High speed sdio pad bist in pad sel"]
pub mod bistin_sel;
#[doc = "High speed sdio pad bist control\n\nRead-write, reset value `0x01`. Fields: [`R`](bist_ctrl::R), [`W`](bist_ctrl::W)."]
pub type BIST_CTRL = crate::Reg<bist_ctrl::BIST_CTRL_SPEC>;
#[doc = "High speed sdio pad bist control"]
pub mod bist_ctrl;
#[doc = "GPIO version register\n\nRead-write, reset value `0x0024_1226`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "GPIO version register"]
pub mod date;
