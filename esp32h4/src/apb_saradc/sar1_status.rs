#[doc = "Register `SAR1_STATUS` reader"]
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
    #[doc = "Bits 0:31 - saradc1 status about data and channel"]
    #[inline(always)]
    pub fn saradc_sar1_status(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`SAR1_STATUS` register"]
pub struct SAR1_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SAR1_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x2000_0000;
}
