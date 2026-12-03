#[doc = "Register `SAR_TOUCH_STATUS%s` reader"]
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
    #[doc = "Bits 0:21 - The data of touch pad 1, depending on the setting of SENS_TOUCH_DATA_SEL."]
    #[inline(always)]
    pub fn data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bits 29:31 - Touch pad 1 debounce value."]
    #[inline(always)]
    pub fn debounce(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
#[doc = "`SAR_TOUCH_STATUS%s` register"]
pub struct SAR_TOUCH_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
