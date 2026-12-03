#[doc = "Register `SAR_MEAS2_MUX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_MEAS2_MUX` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 28:30 - SAR2_PWDET_CCT, PA power detector capacitance tuning."]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - In sleep, force to use RTC to control ADC."]
    #[inline(always)]
    pub fn sar2_rtc_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 28:30 - SAR2_PWDET_CCT, PA power detector capacitance tuning."]
    #[inline(always)]
    pub fn sar2_pwdet_cct(&mut self) -> crate::FieldWriter<'_, SAR_MEAS2_MUX_SPEC, 3> {
        <crate::FieldWriter<'_, SAR_MEAS2_MUX_SPEC, 3>>::new(self, 28)
    }
    #[doc = "Bit 31 - In sleep, force to use RTC to control ADC."]
    #[inline(always)]
    pub fn sar2_rtc_force(&mut self) -> crate::BitWriter<'_, SAR_MEAS2_MUX_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS2_MUX_SPEC>>::new(self, 31)
    }
}
#[doc = "`SAR_MEAS2_MUX` register"]
pub struct SAR_MEAS2_MUX_SPEC;
unsafe impl crate::RegisterSpec for SAR_MEAS2_MUX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
