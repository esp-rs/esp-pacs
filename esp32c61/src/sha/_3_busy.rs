#[doc = "Register `_3_BUSY` reader"]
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
    #[doc = "Bit 0 - Sha3 busy state. 1'b0: idle. 1'b1: busy."]
    #[inline(always)]
    pub fn _3_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
#[doc = "`_3_BUSY` register"]
pub struct _3_BUSY_SPEC;
unsafe impl crate::RegisterSpec for _3_BUSY_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
