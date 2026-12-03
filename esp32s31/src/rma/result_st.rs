#[doc = "Register `RESULT_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - The state of reuse jtag register."]
    #[inline(always)]
    pub fn reuse_jtag_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - The state of reuse download register."]
    #[inline(always)]
    pub fn reuse_download_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - The state of force spi boot reg register."]
    #[inline(always)]
    pub fn force_spi_boot_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
#[doc = "`RESULT_ST` register"]
pub struct RESULT_ST_SPEC;
unsafe impl crate::RegisterSpec for RESULT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
