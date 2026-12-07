#[doc = "Register `IN1` reader"]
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
    #[doc = "Bits 0:21 - GPIO32 ~ 53 input value. Each bit represents a pad input value."]
    #[inline(always)]
    pub fn in_data1_next(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
#[doc = "`IN1` register"]
pub struct IN1_SPEC;
unsafe impl crate::RegisterSpec for IN1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
