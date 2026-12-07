#[doc = "Register `REGISTERRND_ECO_LOW` reader"]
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
    #[doc = "Bits 0:31 - ECO low register"]
    #[inline(always)]
    pub fn registerrnd_eco_low(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`REGISTERRND_ECO_LOW` register"]
pub struct REGISTERRND_ECO_LOW_SPEC;
unsafe impl crate::RegisterSpec for REGISTERRND_ECO_LOW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x037c;
}
