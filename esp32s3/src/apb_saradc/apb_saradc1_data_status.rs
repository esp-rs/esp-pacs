#[doc = "Register `APB_SARADC1_DATA_STATUS` reader"]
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
    #[doc = "Bits 0:16 - apbsaradc sample data"]
    #[inline(always)]
    pub fn saradc1_data(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0001_ffff)
    }
}
#[doc = "`APB_SARADC1_DATA_STATUS` register"]
pub struct APB_SARADC1_DATA_STATUS_SPEC;
unsafe impl crate::RegisterSpec for APB_SARADC1_DATA_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
