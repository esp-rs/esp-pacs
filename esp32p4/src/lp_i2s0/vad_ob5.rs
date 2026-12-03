#[doc = "Register `VAD_OB5` reader"]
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
    #[doc = "Bits 0:31 - Reg offset observe signal"]
    #[inline(always)]
    pub fn offset_ob(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`VAD_OB5` register"]
pub struct VAD_OB5_SPEC;
unsafe impl crate::RegisterSpec for VAD_OB5_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
