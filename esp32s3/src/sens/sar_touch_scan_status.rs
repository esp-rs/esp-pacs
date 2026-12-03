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
    #[doc = "Bits 22:25 - current sample channel"]
    #[inline(always)]
    pub fn sar_touch_scan_curr(&self) -> crate::FieldReader {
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
