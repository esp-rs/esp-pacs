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
    #[doc = "0x10 - GPIO output register for GPIO32-53"]
    #[inline(always)]
    pub const fn out1(self) -> OUT1 {
        unsafe { <OUT1>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - GPIO output set register for GPIO32-53"]
    #[inline(always)]
    pub const fn out1_w1ts(self) -> OUT1_W1TS {
        unsafe { <OUT1_W1TS>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - GPIO output clear register for GPIO32-53"]
    #[inline(always)]
    pub const fn out1_w1tc(self) -> OUT1_W1TC {
        unsafe { <OUT1_W1TC>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - GPIO sdio select register"]
    #[inline(always)]
    pub const fn sdio_select(self) -> SDIO_SELECT {
        unsafe { <SDIO_SELECT>::from_ptr(self.ptr.wrapping_add(28).cast()) }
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
    #[doc = "0x2c - GPIO output enable register for GPIO32-53"]
    #[inline(always)]
    pub const fn enable1(self) -> ENABLE1 {
        unsafe { <ENABLE1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - GPIO output enable set register for GPIO32-53"]
    #[inline(always)]
    pub const fn enable1_w1ts(self) -> ENABLE1_W1TS {
        unsafe { <ENABLE1_W1TS>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - GPIO output enable clear register for GPIO32-53"]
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
    #[doc = "0x40 - GPIO input register for GPIO32-53"]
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
    #[doc = "0x50 - GPIO interrupt status register for GPIO32-53"]
    #[inline(always)]
    pub const fn status1(self) -> STATUS1 {
        unsafe { <STATUS1>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - GPIO interrupt status set register for GPIO32-53"]
    #[inline(always)]
    pub const fn status1_w1ts(self) -> STATUS1_W1TS {
        unsafe { <STATUS1_W1TS>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - GPIO interrupt status clear register for GPIO32-53"]
    #[inline(always)]
    pub const fn status1_w1tc(self) -> STATUS1_W1TC {
        unsafe { <STATUS1_W1TC>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - GPIO PRO_CPU interrupt status register for GPIO0-31"]
    #[inline(always)]
    pub const fn pcpu_int(self) -> PCPU_INT {
        unsafe { <PCPU_INT>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - GPIO PRO_CPU(not shielded) interrupt status register for GPIO0-31"]
    #[inline(always)]
    pub const fn pcpu_nmi_int(self) -> PCPU_NMI_INT {
        unsafe { <PCPU_NMI_INT>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - GPIO CPUSDIO interrupt status register for GPIO0-31"]
    #[inline(always)]
    pub const fn cpusdio_int(self) -> CPUSDIO_INT {
        unsafe { <CPUSDIO_INT>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - GPIO PRO_CPU interrupt status register for GPIO32-53"]
    #[inline(always)]
    pub const fn pcpu_int1(self) -> PCPU_INT1 {
        unsafe { <PCPU_INT1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - GPIO PRO_CPU(not shielded) interrupt status register for GPIO32-53"]
    #[inline(always)]
    pub const fn pcpu_nmi_int1(self) -> PCPU_NMI_INT1 {
        unsafe { <PCPU_NMI_INT1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - GPIO CPUSDIO interrupt status register for GPIO32-53"]
    #[inline(always)]
    pub const fn cpusdio_int1(self) -> CPUSDIO_INT1 {
        unsafe { <CPUSDIO_INT1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74..0x14c - GPIO pin configuration register"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 54][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(116 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x74..0x14c - GPIO pin configuration register"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(116), 4, 54) }
    }
    #[doc = "0x14c - GPIO interrupt source register for GPIO0-31"]
    #[inline(always)]
    pub const fn status_next(self) -> STATUS_NEXT {
        unsafe { <STATUS_NEXT>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - GPIO interrupt source register for GPIO32-53"]
    #[inline(always)]
    pub const fn status_next1(self) -> STATUS_NEXT1 {
        unsafe { <STATUS_NEXT1>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154..0x554 - GPIO input function configuration register"]
    #[inline(always)]
    pub const fn func_in_sel_cfg(self, n: usize) -> FUNC_IN_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 256][n];
        unsafe { <FUNC_IN_SEL_CFG>::from_ptr(self.ptr.wrapping_add(340 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x154..0x554 - GPIO input function configuration register"]
    #[inline(always)]
    pub fn func_in_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_IN_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(340), 4, 256) }
    }
    #[doc = "0x554..0x62c - GPIO output function select register"]
    #[inline(always)]
    pub const fn func_out_sel_cfg(self, n: usize) -> FUNC_OUT_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 54][n];
        unsafe { <FUNC_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(1364 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x554..0x62c - GPIO output function select register"]
    #[inline(always)]
    pub fn func_out_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_OUT_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(1364), 4, 54) }
    }
    #[doc = "0x62c - GPIO clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1580).cast()) }
    }
    #[doc = "0x6fc - GPIO version register"]
    #[inline(always)]
    pub const fn reg_date(self) -> REG_DATE {
        unsafe { <REG_DATE>::from_ptr(self.ptr.wrapping_add(1788).cast()) }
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
#[doc = "GPIO output register for GPIO32-53\n\nRead-write, reset value `0`. Fields: [`R`](out1::R), [`W`](out1::W)."]
pub type OUT1 = crate::Reg<out1::OUT1_SPEC>;
#[doc = "GPIO output register for GPIO32-53"]
pub mod out1;
#[doc = "GPIO output set register for GPIO32-53\n\nWrite-only, reset value `0`. Fields: [`W`](out1_w1ts::W)."]
pub type OUT1_W1TS = crate::Reg<out1_w1ts::OUT1_W1TS_SPEC>;
#[doc = "GPIO output set register for GPIO32-53"]
pub mod out1_w1ts;
#[doc = "GPIO output clear register for GPIO32-53\n\nWrite-only, reset value `0`. Fields: [`W`](out1_w1tc::W)."]
pub type OUT1_W1TC = crate::Reg<out1_w1tc::OUT1_W1TC_SPEC>;
#[doc = "GPIO output clear register for GPIO32-53"]
pub mod out1_w1tc;
#[doc = "GPIO sdio select register\n\nRead-write, reset value `0`. Fields: [`R`](sdio_select::R), [`W`](sdio_select::W)."]
pub type SDIO_SELECT = crate::Reg<sdio_select::SDIO_SELECT_SPEC>;
#[doc = "GPIO sdio select register"]
pub mod sdio_select;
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
#[doc = "GPIO output enable register for GPIO32-53\n\nRead-write, reset value `0`. Fields: [`R`](enable1::R), [`W`](enable1::W)."]
pub type ENABLE1 = crate::Reg<enable1::ENABLE1_SPEC>;
#[doc = "GPIO output enable register for GPIO32-53"]
pub mod enable1;
#[doc = "GPIO output enable set register for GPIO32-53\n\nWrite-only, reset value `0`. Fields: [`W`](enable1_w1ts::W)."]
pub type ENABLE1_W1TS = crate::Reg<enable1_w1ts::ENABLE1_W1TS_SPEC>;
#[doc = "GPIO output enable set register for GPIO32-53"]
pub mod enable1_w1ts;
#[doc = "GPIO output enable clear register for GPIO32-53\n\nWrite-only, reset value `0`. Fields: [`W`](enable1_w1tc::W)."]
pub type ENABLE1_W1TC = crate::Reg<enable1_w1tc::ENABLE1_W1TC_SPEC>;
#[doc = "GPIO output enable clear register for GPIO32-53"]
pub mod enable1_w1tc;
#[doc = "pad strapping register\n\nRead-only, reset value `0`. Fields: [`R`](strap::R)."]
pub type STRAP = crate::Reg<strap::STRAP_SPEC>;
#[doc = "pad strapping register"]
pub mod strap;
#[doc = "GPIO input register for GPIO0-31\n\nRead-write, reset value `0`. Fields: [`R`](in_::R), [`W`](in_::W)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "GPIO input register for GPIO0-31"]
pub mod in_;
#[doc = "GPIO input register for GPIO32-53\n\nRead-write, reset value `0`. Fields: [`R`](in1::R), [`W`](in1::W)."]
pub type IN1 = crate::Reg<in1::IN1_SPEC>;
#[doc = "GPIO input register for GPIO32-53"]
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
#[doc = "GPIO interrupt status register for GPIO32-53\n\nRead-write, reset value `0`. Fields: [`R`](status1::R), [`W`](status1::W)."]
pub type STATUS1 = crate::Reg<status1::STATUS1_SPEC>;
#[doc = "GPIO interrupt status register for GPIO32-53"]
pub mod status1;
#[doc = "GPIO interrupt status set register for GPIO32-53\n\nWrite-only, reset value `0`. Fields: [`W`](status1_w1ts::W)."]
pub type STATUS1_W1TS = crate::Reg<status1_w1ts::STATUS1_W1TS_SPEC>;
#[doc = "GPIO interrupt status set register for GPIO32-53"]
pub mod status1_w1ts;
#[doc = "GPIO interrupt status clear register for GPIO32-53\n\nWrite-only, reset value `0`. Fields: [`W`](status1_w1tc::W)."]
pub type STATUS1_W1TC = crate::Reg<status1_w1tc::STATUS1_W1TC_SPEC>;
#[doc = "GPIO interrupt status clear register for GPIO32-53"]
pub mod status1_w1tc;
#[doc = "GPIO PRO_CPU interrupt status register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](pcpu_int::R)."]
pub type PCPU_INT = crate::Reg<pcpu_int::PCPU_INT_SPEC>;
#[doc = "GPIO PRO_CPU interrupt status register for GPIO0-31"]
pub mod pcpu_int;
#[doc = "GPIO PRO_CPU(not shielded) interrupt status register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](pcpu_nmi_int::R)."]
pub type PCPU_NMI_INT = crate::Reg<pcpu_nmi_int::PCPU_NMI_INT_SPEC>;
#[doc = "GPIO PRO_CPU(not shielded) interrupt status register for GPIO0-31"]
pub mod pcpu_nmi_int;
#[doc = "GPIO CPUSDIO interrupt status register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](cpusdio_int::R)."]
pub type CPUSDIO_INT = crate::Reg<cpusdio_int::CPUSDIO_INT_SPEC>;
#[doc = "GPIO CPUSDIO interrupt status register for GPIO0-31"]
pub mod cpusdio_int;
#[doc = "GPIO PRO_CPU interrupt status register for GPIO32-53\n\nRead-only, reset value `0`. Fields: [`R`](pcpu_int1::R)."]
pub type PCPU_INT1 = crate::Reg<pcpu_int1::PCPU_INT1_SPEC>;
#[doc = "GPIO PRO_CPU interrupt status register for GPIO32-53"]
pub mod pcpu_int1;
#[doc = "GPIO PRO_CPU(not shielded) interrupt status register for GPIO32-53\n\nRead-only, reset value `0`. Fields: [`R`](pcpu_nmi_int1::R)."]
pub type PCPU_NMI_INT1 = crate::Reg<pcpu_nmi_int1::PCPU_NMI_INT1_SPEC>;
#[doc = "GPIO PRO_CPU(not shielded) interrupt status register for GPIO32-53"]
pub mod pcpu_nmi_int1;
#[doc = "GPIO CPUSDIO interrupt status register for GPIO32-53\n\nRead-only, reset value `0`. Fields: [`R`](cpusdio_int1::R)."]
pub type CPUSDIO_INT1 = crate::Reg<cpusdio_int1::CPUSDIO_INT1_SPEC>;
#[doc = "GPIO CPUSDIO interrupt status register for GPIO32-53"]
pub mod cpusdio_int1;
#[doc = "GPIO pin configuration register\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "GPIO pin configuration register"]
pub mod pin;
#[doc = "GPIO interrupt source register for GPIO0-31\n\nRead-only, reset value `0`. Fields: [`R`](status_next::R)."]
pub type STATUS_NEXT = crate::Reg<status_next::STATUS_NEXT_SPEC>;
#[doc = "GPIO interrupt source register for GPIO0-31"]
pub mod status_next;
#[doc = "GPIO interrupt source register for GPIO32-53\n\nRead-only, reset value `0`. Fields: [`R`](status_next1::R)."]
pub type STATUS_NEXT1 = crate::Reg<status_next1::STATUS_NEXT1_SPEC>;
#[doc = "GPIO interrupt source register for GPIO32-53"]
pub mod status_next1;
#[doc = "GPIO input function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](func_in_sel_cfg::R), [`W`](func_in_sel_cfg::W)."]
pub type FUNC_IN_SEL_CFG = crate::Reg<func_in_sel_cfg::FUNC_IN_SEL_CFG_SPEC>;
#[doc = "GPIO input function configuration register"]
pub mod func_in_sel_cfg;
#[doc = "GPIO output function select register\n\nRead-write, reset value `0x0100`. Fields: [`R`](func_out_sel_cfg::R), [`W`](func_out_sel_cfg::W)."]
pub type FUNC_OUT_SEL_CFG = crate::Reg<func_out_sel_cfg::FUNC_OUT_SEL_CFG_SPEC>;
#[doc = "GPIO output function select register"]
pub mod func_out_sel_cfg;
#[doc = "GPIO clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "GPIO clock gate register"]
pub mod clock_gate;
pub use crate::aes::{date as reg_date, DATE as REG_DATE};
