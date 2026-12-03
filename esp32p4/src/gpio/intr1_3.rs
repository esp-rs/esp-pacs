#[doc = "Register `INTR1_3` reader"]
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
    #[doc = "Bits 0:24 - GPIO interrupt 3 status register for GPIO32-56"]
    #[inline(always)]
    pub fn int1_3(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x01ff_ffff)
    }
}
#[doc = "`INTR1_3` register"]
pub struct INTR1_3_SPEC;
unsafe impl crate::RegisterSpec for INTR1_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
