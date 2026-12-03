#[doc = "Register `SHA_BUSY` reader"]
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
    #[doc = "Bit 0 - Represents the working status of the SHA accelerator in the ECDSA process.\\\\ 0: IDLE\\\\ 1: BUSY\\\\"]
    #[inline(always)]
    pub fn sha_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`SHA_BUSY` register"]
pub struct SHA_BUSY_SPEC;
unsafe impl crate::RegisterSpec for SHA_BUSY_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
