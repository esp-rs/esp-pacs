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
    pub const fn config0(self) -> CONFIG0 {
        unsafe { <CONFIG0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04..0x14 - WDT configuration register"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CONFIG1` register.</div>"]
    #[inline(always)]
    pub const fn config(self, n: usize) -> CONFIG {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(4 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x04..0x14 - WDT configuration register"]
    #[inline(always)]
    pub fn config_iter(self) -> crate::ArrayIter<CONFIG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(4), 4, 4) }
    }
    #[doc = "0x14 - need_des"]
    #[inline(always)]
    pub const fn feed(self) -> FEED {
        unsafe { <FEED>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - need_des"]
    #[inline(always)]
    pub const fn wprotect(self) -> WPROTECT {
        unsafe { <WPROTECT>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - need_des"]
    #[inline(always)]
    pub const fn swd_config(self) -> SWD_CONFIG {
        unsafe { <SWD_CONFIG>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - need_des"]
    #[inline(always)]
    pub const fn swd_wprotect(self) -> SWD_WPROTECT {
        unsafe { <SWD_WPROTECT>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - need_des"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - need_des"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - need_des"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "need_des\n\nRead-write, reset value `0x0001_3214`. Fields: [`R`](config0::R), [`W`](config0::W)."]
pub type CONFIG0 = crate::Reg<config0::CONFIG0_SPEC>;
#[doc = "need_des"]
pub mod config0;
#[doc = "WDT configuration register\n\nRead-write, reset value `0x0003_0d40`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "WDT configuration register"]
pub mod config;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](feed::W)."]
pub type FEED = crate::Reg<feed::FEED_SPEC>;
#[doc = "need_des"]
pub mod feed;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](wprotect::R), [`W`](wprotect::W)."]
pub type WPROTECT = crate::Reg<wprotect::WPROTECT_SPEC>;
#[doc = "need_des"]
pub mod wprotect;
#[doc = "need_des\n\nRead-write, reset value `0x12c0_0000`. Fields: [`R`](swd_config::R), [`W`](swd_config::W)."]
pub type SWD_CONFIG = crate::Reg<swd_config::SWD_CONFIG_SPEC>;
#[doc = "need_des"]
pub mod swd_config;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](swd_wprotect::R), [`W`](swd_wprotect::W)."]
pub type SWD_WPROTECT = crate::Reg<swd_wprotect::SWD_WPROTECT_SPEC>;
#[doc = "need_des"]
pub mod swd_wprotect;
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
#[doc = "need_des\n\nRead-write, reset value `0x0221_2060`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
