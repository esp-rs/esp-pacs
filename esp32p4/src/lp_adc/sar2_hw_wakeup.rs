#[doc = "Register `SAR2_HW_WAKEUP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR2_HW_WAKEUP` writer"]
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
    #[doc = "Bit 0 - Enable hardware automatic sampling."]
    #[inline(always)]
    pub fn adc2_hw_read_en_i(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:16 - Hardware automatic sampling rate."]
    #[inline(always)]
    pub fn adc2_hw_read_rate_i(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Enable hardware automatic sampling."]
    #[inline(always)]
    pub fn adc2_hw_read_en_i(&mut self) -> crate::BitWriter<'_, SAR2_HW_WAKEUP_SPEC> {
        <crate::BitWriter<'_, SAR2_HW_WAKEUP_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:16 - Hardware automatic sampling rate."]
    #[inline(always)]
    pub fn adc2_hw_read_rate_i(&mut self) -> crate::FieldWriter<'_, SAR2_HW_WAKEUP_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SAR2_HW_WAKEUP_SPEC, 16, u16>>::new(self, 1)
    }
}
#[doc = "`SAR2_HW_WAKEUP` register"]
pub struct SAR2_HW_WAKEUP_SPEC;
unsafe impl crate::RegisterSpec for SAR2_HW_WAKEUP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc8;
}
