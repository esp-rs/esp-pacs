#[doc = "Register `GMAC0_PAD_BIST_INT_ST` reader"]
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
    #[doc = "Bit 0 - the masked interrupt status of gmac0 pad bist ok interrupt"]
    #[inline(always)]
    pub fn gmac0_pad_bist_ok_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - the masked interrupt status of gmac0 pad bist fail interrupt"]
    #[inline(always)]
    pub fn gmac0_pad_bist_fail_int_st(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`GMAC0_PAD_BIST_INT_ST` register"]
pub struct GMAC0_PAD_BIST_INT_ST_SPEC;
unsafe impl crate::RegisterSpec for GMAC0_PAD_BIST_INT_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
