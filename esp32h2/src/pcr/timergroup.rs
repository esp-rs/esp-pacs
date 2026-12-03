#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster TIMERGROUP%s, containing TIMERGROUP?_CONF, TIMERGROUP?_TIMER_CLK_CONF, TIMERGROUP?_WDT_CLK_CONF"]
pub struct TIMERGROUP {
    ptr: *mut u8,
}
unsafe impl Send for TIMERGROUP {}
unsafe impl crate::FromPtr for TIMERGROUP {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl TIMERGROUP {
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
    #[doc = "0x00 - TIMERGROUP0 configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - TIMERGROUP0_TIMER_CLK configuration register"]
    #[inline(always)]
    pub const fn timer_clk_conf(self) -> TIMER_CLK_CONF {
        unsafe { <TIMER_CLK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - TIMERGROUP0_WDT_CLK configuration register"]
    #[inline(always)]
    pub const fn wdt_clk_conf(self) -> WDT_CLK_CONF {
        unsafe { <WDT_CLK_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
}
#[doc = "TIMERGROUP0 configuration register\n\nRead-write, reset value `0x1d`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "TIMERGROUP0 configuration register"]
pub mod conf;
#[doc = "TIMERGROUP0_TIMER_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](timer_clk_conf::R), [`W`](timer_clk_conf::W)."]
pub type TIMER_CLK_CONF = crate::Reg<timer_clk_conf::TIMER_CLK_CONF_SPEC>;
#[doc = "TIMERGROUP0_TIMER_CLK configuration register"]
pub mod timer_clk_conf;
#[doc = "TIMERGROUP0_WDT_CLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](wdt_clk_conf::R), [`W`](wdt_clk_conf::W)."]
pub type WDT_CLK_CONF = crate::Reg<wdt_clk_conf::WDT_CLK_CONF_SPEC>;
#[doc = "TIMERGROUP0_WDT_CLK configuration register"]
pub mod wdt_clk_conf;
