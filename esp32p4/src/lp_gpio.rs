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
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Reserved"]
    #[inline(always)]
    pub const fn ver_date(self) -> VER_DATE {
        unsafe { <VER_DATE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Reserved"]
    #[inline(always)]
    pub const fn out(self) -> OUT {
        unsafe { <OUT>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Reserved"]
    #[inline(always)]
    pub const fn out_w1ts(self) -> OUT_W1TS {
        unsafe { <OUT_W1TS>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Reserved"]
    #[inline(always)]
    pub const fn out_w1tc(self) -> OUT_W1TC {
        unsafe { <OUT_W1TC>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Reserved"]
    #[inline(always)]
    pub const fn enable(self) -> ENABLE {
        unsafe { <ENABLE>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Reserved"]
    #[inline(always)]
    pub const fn enable_w1ts(self) -> ENABLE_W1TS {
        unsafe { <ENABLE_W1TS>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Reserved"]
    #[inline(always)]
    pub const fn enable_w1tc(self) -> ENABLE_W1TC {
        unsafe { <ENABLE_W1TC>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Reserved"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Reserved"]
    #[inline(always)]
    pub const fn status_w1ts(self) -> STATUS_W1TS {
        unsafe { <STATUS_W1TS>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Reserved"]
    #[inline(always)]
    pub const fn status_w1tc(self) -> STATUS_W1TC {
        unsafe { <STATUS_W1TC>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Reserved"]
    #[inline(always)]
    pub const fn status_next(self) -> STATUS_NEXT {
        unsafe { <STATUS_NEXT>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Reserved"]
    #[inline(always)]
    pub const fn in_(self) -> IN {
        unsafe { <IN>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34..0x74 - LP GPIO pin configuration register"]
    #[inline(always)]
    pub const fn pin(self, n: usize) -> PIN {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <PIN>::from_ptr(self.ptr.wrapping_add(52 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x34..0x74 - LP GPIO pin configuration register"]
    #[inline(always)]
    pub fn pin_iter(self) -> crate::ArrayIter<PIN> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(52), 4, 16) }
    }
    #[doc = "0x74..0xac - LP GPIO input function configuration register"]
    #[inline(always)]
    pub const fn func_in_sel_cfg(self, n: usize) -> FUNC_IN_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 14][n];
        unsafe { <FUNC_IN_SEL_CFG>::from_ptr(self.ptr.wrapping_add(116 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x74..0xac - LP GPIO input function configuration register"]
    #[inline(always)]
    pub fn func_in_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_IN_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(116), 4, 14) }
    }
    #[doc = "0xf4..0x134 - LP GPIO output function configuration register"]
    #[inline(always)]
    pub const fn func_out_sel_cfg(self, n: usize) -> FUNC_OUT_SEL_CFG {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <FUNC_OUT_SEL_CFG>::from_ptr(self.ptr.wrapping_add(244 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xf4..0x134 - LP GPIO output function configuration register"]
    #[inline(always)]
    pub fn func_out_sel_cfg_iter(self) -> crate::ArrayIter<FUNC_OUT_SEL_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(244), 4, 16) }
    }
}
#[doc = "Reserved\n\nRead-write, reset value `0x01`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "Reserved"]
pub mod clk_en;
#[doc = "Reserved\n\nRead-write, reset value `0x0023_0323`. Fields: [`R`](ver_date::R), [`W`](ver_date::W)."]
pub type VER_DATE = crate::Reg<ver_date::VER_DATE_SPEC>;
#[doc = "Reserved"]
pub mod ver_date;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](out::R), [`W`](out::W)."]
pub type OUT = crate::Reg<out::OUT_SPEC>;
#[doc = "Reserved"]
pub mod out;
#[doc = "Reserved\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1ts::W)."]
pub type OUT_W1TS = crate::Reg<out_w1ts::OUT_W1TS_SPEC>;
#[doc = "Reserved"]
pub mod out_w1ts;
#[doc = "Reserved\n\nWrite-only, reset value `0`. Fields: [`W`](out_w1tc::W)."]
pub type OUT_W1TC = crate::Reg<out_w1tc::OUT_W1TC_SPEC>;
#[doc = "Reserved"]
pub mod out_w1tc;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](enable::R), [`W`](enable::W)."]
pub type ENABLE = crate::Reg<enable::ENABLE_SPEC>;
#[doc = "Reserved"]
pub mod enable;
#[doc = "Reserved\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1ts::W)."]
pub type ENABLE_W1TS = crate::Reg<enable_w1ts::ENABLE_W1TS_SPEC>;
#[doc = "Reserved"]
pub mod enable_w1ts;
#[doc = "Reserved\n\nWrite-only, reset value `0`. Fields: [`W`](enable_w1tc::W)."]
pub type ENABLE_W1TC = crate::Reg<enable_w1tc::ENABLE_W1TC_SPEC>;
#[doc = "Reserved"]
pub mod enable_w1tc;
#[doc = "Reserved\n\nRead-write, reset value `0`. Fields: [`R`](status::R), [`W`](status::W)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "Reserved"]
pub mod status;
#[doc = "Reserved\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1ts::W)."]
pub type STATUS_W1TS = crate::Reg<status_w1ts::STATUS_W1TS_SPEC>;
#[doc = "Reserved"]
pub mod status_w1ts;
#[doc = "Reserved\n\nWrite-only, reset value `0`. Fields: [`W`](status_w1tc::W)."]
pub type STATUS_W1TC = crate::Reg<status_w1tc::STATUS_W1TC_SPEC>;
#[doc = "Reserved"]
pub mod status_w1tc;
#[doc = "Reserved\n\nRead-only, reset value `0`. Fields: [`R`](status_next::R)."]
pub type STATUS_NEXT = crate::Reg<status_next::STATUS_NEXT_SPEC>;
#[doc = "Reserved"]
pub mod status_next;
#[doc = "Reserved\n\nRead-only, reset value `0`. Fields: [`R`](in_::R)."]
pub type IN = crate::Reg<in_::IN_SPEC>;
#[doc = "Reserved"]
pub mod in_;
#[doc = "LP GPIO pin configuration register\n\nRead-write, reset value `0`. Fields: [`R`](pin::R), [`W`](pin::W)."]
pub type PIN = crate::Reg<pin::PIN_SPEC>;
#[doc = "LP GPIO pin configuration register"]
pub mod pin;
#[doc = "LP GPIO input function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](func_in_sel_cfg::R), [`W`](func_in_sel_cfg::W)."]
pub type FUNC_IN_SEL_CFG = crate::Reg<func_in_sel_cfg::FUNC_IN_SEL_CFG_SPEC>;
#[doc = "LP GPIO input function configuration register"]
pub mod func_in_sel_cfg;
#[doc = "LP GPIO output function configuration register\n\nRead-write, reset value `0`. Fields: [`R`](func_out_sel_cfg::R), [`W`](func_out_sel_cfg::W)."]
pub type FUNC_OUT_SEL_CFG = crate::Reg<func_out_sel_cfg::FUNC_OUT_SEL_CFG_SPEC>;
#[doc = "LP GPIO output function configuration register"]
pub mod func_out_sel_cfg;
