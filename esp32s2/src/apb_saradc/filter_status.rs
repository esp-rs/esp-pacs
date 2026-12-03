#[doc = "Register `FILTER_STATUS` reader"]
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
    #[doc = "Bits 0:15 - ADC2 filter data."]
    #[inline(always)]
    pub fn adc2_filter_data(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - ADC1 filter data."]
    #[inline(always)]
    pub fn adc1_filter_data(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`FILTER_STATUS` register"]
pub struct FILTER_STATUS_SPEC;
unsafe impl crate::RegisterSpec for FILTER_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
