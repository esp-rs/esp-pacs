#[doc = "Register `SAR_TOUCH_SCAN_STATUS` reader"]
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
    #[doc = "Bits 0:21 - Denoise measure value from touch sensor 0."]
    #[inline(always)]
    pub fn touch_denoise_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
    #[doc = "Bits 22:25 - Current pad in scan status"]
    #[inline(always)]
    pub fn touch_scan_curr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x0f) as u8)
    }
}
#[doc = "`SAR_TOUCH_SCAN_STATUS` register"]
pub struct SAR_TOUCH_SCAN_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_SCAN_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
