#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster UART%s, containing UART?_CONF, UART?_SCLK_CONF, UART?_MEM_LP_CTRL"]
pub struct UART {
    ptr: *mut u8,
}
unsafe impl Send for UART {}
unsafe impl crate::FromPtr for UART {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl UART {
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
    #[doc = "0x00 - UART0 configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - UART0_SCLK configuration register"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - UART0 memory power control register"]
    #[inline(always)]
    pub const fn mem_lp_ctrl(self) -> MEM_LP_CTRL {
        unsafe { <MEM_LP_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
}
#[doc = "UART0 configuration register\n\nRead-write, reset value `0x05`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "UART0 configuration register"]
pub mod conf;
#[doc = "UART0_SCLK configuration register\n\nRead-write, reset value `0x0040_0000`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "UART0_SCLK configuration register"]
pub mod clk_conf;
#[doc = "UART0 memory power control register\n\nRead-write, reset value `0`. Fields: [`R`](mem_lp_ctrl::R), [`W`](mem_lp_ctrl::W)."]
pub type MEM_LP_CTRL = crate::Reg<mem_lp_ctrl::MEM_LP_CTRL_SPEC>;
#[doc = "UART0 memory power control register"]
pub mod mem_lp_ctrl;
