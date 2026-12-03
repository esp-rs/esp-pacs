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
    #[doc = "0x00 - Peri backup control register"]
    #[inline(always)]
    pub const fn regdma_conf(self) -> REGDMA_CONF {
        unsafe { <REGDMA_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Clock control register"]
    #[inline(always)]
    pub const fn regdma_clk_conf(self) -> REGDMA_CLK_CONF {
        unsafe { <REGDMA_CLK_CONF>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - ETM start ctrl reg"]
    #[inline(always)]
    pub const fn regdma_etm_ctrl(self) -> REGDMA_ETM_CTRL {
        unsafe { <REGDMA_ETM_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - current link addr"]
    #[inline(always)]
    pub const fn regdma_current_link_addr(self) -> REGDMA_CURRENT_LINK_ADDR {
        unsafe { <REGDMA_CURRENT_LINK_ADDR>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Backup addr"]
    #[inline(always)]
    pub const fn regdma_peri_addr(self) -> REGDMA_PERI_ADDR {
        unsafe { <REGDMA_PERI_ADDR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - mem addr"]
    #[inline(always)]
    pub const fn regdma_mem_addr(self) -> REGDMA_MEM_ADDR {
        unsafe { <REGDMA_MEM_ADDR>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Read only register for error and done"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Read only register for error and done"]
    #[inline(always)]
    pub const fn regdma_grant_result(self) -> REGDMA_GRANT_RESULT {
        unsafe { <REGDMA_GRANT_RESULT>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x3fc - Date register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Peri backup control register\n\nRead-write, reset value `0`. Fields: [`R`](regdma_conf::R), [`W`](regdma_conf::W)."]
pub type REGDMA_CONF = crate::Reg<regdma_conf::REGDMA_CONF_SPEC>;
#[doc = "Peri backup control register"]
pub mod regdma_conf;
#[doc = "Clock control register\n\nRead-write, reset value `0`. Fields: [`R`](regdma_clk_conf::R), [`W`](regdma_clk_conf::W)."]
pub type REGDMA_CLK_CONF = crate::Reg<regdma_clk_conf::REGDMA_CLK_CONF_SPEC>;
#[doc = "Clock control register"]
pub mod regdma_clk_conf;
#[doc = "ETM start ctrl reg\n\nRead-write, reset value `0`. Fields: [`R`](regdma_etm_ctrl::R), [`W`](regdma_etm_ctrl::W)."]
pub type REGDMA_ETM_CTRL = crate::Reg<regdma_etm_ctrl::REGDMA_ETM_CTRL_SPEC>;
#[doc = "ETM start ctrl reg"]
pub mod regdma_etm_ctrl;
#[doc = "current link addr\n\nRead-only, reset value `0`. Fields: [`R`](regdma_current_link_addr::R)."]
pub type REGDMA_CURRENT_LINK_ADDR =
    crate::Reg<regdma_current_link_addr::REGDMA_CURRENT_LINK_ADDR_SPEC>;
#[doc = "current link addr"]
pub mod regdma_current_link_addr;
#[doc = "Backup addr\n\nRead-only, reset value `0`. Fields: [`R`](regdma_peri_addr::R)."]
pub type REGDMA_PERI_ADDR = crate::Reg<regdma_peri_addr::REGDMA_PERI_ADDR_SPEC>;
#[doc = "Backup addr"]
pub mod regdma_peri_addr;
#[doc = "mem addr\n\nRead-only, reset value `0`. Fields: [`R`](regdma_mem_addr::R)."]
pub type REGDMA_MEM_ADDR = crate::Reg<regdma_mem_addr::REGDMA_MEM_ADDR_SPEC>;
#[doc = "mem addr"]
pub mod regdma_mem_addr;
#[doc = "Read only register for error and done\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_ena;
#[doc = "Read only register for error and done\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_raw;
#[doc = "Read only register for error and done\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_clr;
#[doc = "Read only register for error and done\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Read only register for error and done"]
pub mod int_st;
#[doc = "Read only register for error and done\n\nRead-write, reset value `0`. Fields: [`R`](regdma_grant_result::R), [`W`](regdma_grant_result::W)."]
pub type REGDMA_GRANT_RESULT = crate::Reg<regdma_grant_result::REGDMA_GRANT_RESULT_SPEC>;
#[doc = "Read only register for error and done"]
pub mod regdma_grant_result;
pub use crate::dma::{date, DATE};
