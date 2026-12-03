#[doc = "Register `_1_TXLINK_DSCR_BF1` reader"]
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
    #[doc = "Bits 0:31"]
    #[inline(always)]
    pub fn slc1_txlink_dscr_bf1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`_1_TXLINK_DSCR_BF1` register"]
pub struct _1_TXLINK_DSCR_BF1_SPEC;
unsafe impl crate::RegisterSpec for _1_TXLINK_DSCR_BF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
