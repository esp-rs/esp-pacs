#[doc = "Register `PROCPU_INT1` reader"]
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
    #[doc = "Bits 0:1 - GPIO_PROCPU_INT interrupt status register for GPIO32-33"]
    #[inline(always)]
    pub fn procpu_int1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
}
#[doc = "`PROCPU_INT1` register"]
pub struct PROCPU_INT1_SPEC;
unsafe impl crate::RegisterSpec for PROCPU_INT1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
