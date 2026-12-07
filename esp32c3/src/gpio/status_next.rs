#[doc = "Register `STATUS_NEXT` reader"]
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
    #[doc = "Bits 0:25 - GPIO interrupt source register for GPIO0-25"]
    #[inline(always)]
    pub fn status_interrupt_next(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
}
#[doc = "`STATUS_NEXT` register"]
pub struct STATUS_NEXT_SPEC;
unsafe impl crate::RegisterSpec for STATUS_NEXT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
