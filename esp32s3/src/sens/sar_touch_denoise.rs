#[doc = "Register `SAR_TOUCH_DENOISE` reader"]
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
    #[doc = "Bits 0:21 - configure touch controller"]
    #[inline(always)]
    pub fn data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
#[doc = "`SAR_TOUCH_DENOISE` register"]
pub struct SAR_TOUCH_DENOISE_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_DENOISE_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
