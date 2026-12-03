#[doc = "Register `SAR_MEAS1_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_MEAS1_CTRL2` writer"]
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
    #[doc = "Bits 0:15 - SAR ADC1 data"]
    #[inline(always)]
    pub fn meas1_data_sar(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - Indicate SAR ADC1 conversion is done."]
    #[inline(always)]
    pub fn meas1_done_sar(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - SAR ADC1 controller (in RTC) starts conversion, active only when SENS_MEAS1_START_FORCE = 1."]
    #[inline(always)]
    pub fn meas1_start_sar(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - 1: SAR ADC1 controller (in RTC) is started by software. 0: SAR ADC1 controller is started by ULP coprocessor."]
    #[inline(always)]
    pub fn meas1_start_force(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bits 19:30 - SAR ADC1 pad enable bitmap, active only when SENS_SAR1_EN_PAD_FORCE = 1."]
    #[inline(always)]
    pub fn sar1_en_pad(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 19) & 0x0fff) as u16)
    }
    #[doc = "Bit 31 - 1: SAR ADC1 pad enable bitmap is controlled by software. 0: SAR ADC1 pad enable bitmap is controlled by ULP coprocessor."]
    #[inline(always)]
    pub fn sar1_en_pad_force(&self) -> crate::BitReader {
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
    #[doc = "Bit 17 - SAR ADC1 controller (in RTC) starts conversion, active only when SENS_MEAS1_START_FORCE = 1."]
    #[inline(always)]
    pub fn meas1_start_sar(&mut self) -> crate::BitWriter<'_, SAR_MEAS1_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS1_CTRL2_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - 1: SAR ADC1 controller (in RTC) is started by software. 0: SAR ADC1 controller is started by ULP coprocessor."]
    #[inline(always)]
    pub fn meas1_start_force(&mut self) -> crate::BitWriter<'_, SAR_MEAS1_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS1_CTRL2_SPEC>>::new(self, 18)
    }
    #[doc = "Bits 19:30 - SAR ADC1 pad enable bitmap, active only when SENS_SAR1_EN_PAD_FORCE = 1."]
    #[inline(always)]
    pub fn sar1_en_pad(&mut self) -> crate::FieldWriter<'_, SAR_MEAS1_CTRL2_SPEC, 12, u16> {
        <crate::FieldWriter<'_, SAR_MEAS1_CTRL2_SPEC, 12, u16>>::new(self, 19)
    }
    #[doc = "Bit 31 - 1: SAR ADC1 pad enable bitmap is controlled by software. 0: SAR ADC1 pad enable bitmap is controlled by ULP coprocessor."]
    #[inline(always)]
    pub fn sar1_en_pad_force(&mut self) -> crate::BitWriter<'_, SAR_MEAS1_CTRL2_SPEC> {
        <crate::BitWriter<'_, SAR_MEAS1_CTRL2_SPEC>>::new(self, 31)
    }
}
#[doc = "`SAR_MEAS1_CTRL2` register"]
pub struct SAR_MEAS1_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SAR_MEAS1_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
