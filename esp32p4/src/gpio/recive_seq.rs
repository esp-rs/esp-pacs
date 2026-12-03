#[doc = "Register `RECIVE_SEQ` reader"]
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
    #[doc = "Bits 0:31 - High speed sdio pad bist recive sequence"]
    #[inline(always)]
    pub fn recive_seq(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`RECIVE_SEQ` register"]
pub struct RECIVE_SEQ_SPEC;
unsafe impl crate::RegisterSpec for RECIVE_SEQ_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
