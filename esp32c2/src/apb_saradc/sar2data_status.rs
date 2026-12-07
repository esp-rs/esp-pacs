#[doc = "Register `SAR2DATA_STATUS` reader"]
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
    #[doc = "Bits 0:16 - Need add description"]
    #[inline(always)]
    pub fn saradc2_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "`SAR2DATA_STATUS` register"]
pub struct SAR2DATA_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SAR2DATA_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
