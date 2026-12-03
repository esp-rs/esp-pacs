#[doc = "Register `CH_GAMMA_RANGE%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH_GAMMA_RANGE%s` writer"]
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
    #[doc = "Bit 0 - Duty increase or decrease"]
    #[inline(always)]
    pub fn duty_inc(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:10 - Duty cycle"]
    #[inline(always)]
    pub fn duty_cycle(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0x03ff) as u16)
    }
    #[doc = "Bits 11:20 - Gamma scale"]
    #[inline(always)]
    pub fn scale(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x03ff) as u16)
    }
    #[doc = "Bits 21:30 - Duty number"]
    #[inline(always)]
    pub fn duty_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 21) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Duty increase or decrease"]
    #[inline(always)]
    pub fn duty_inc(&mut self) -> crate::BitWriter<'_, CH_GAMMA_RANGE_SPEC> {
        <crate::BitWriter<'_, CH_GAMMA_RANGE_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:10 - Duty cycle"]
    #[inline(always)]
    pub fn duty_cycle(&mut self) -> crate::FieldWriter<'_, CH_GAMMA_RANGE_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CH_GAMMA_RANGE_SPEC, 10, u16>>::new(self, 1)
    }
    #[doc = "Bits 11:20 - Gamma scale"]
    #[inline(always)]
    pub fn scale(&mut self) -> crate::FieldWriter<'_, CH_GAMMA_RANGE_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CH_GAMMA_RANGE_SPEC, 10, u16>>::new(self, 11)
    }
    #[doc = "Bits 21:30 - Duty number"]
    #[inline(always)]
    pub fn duty_num(&mut self) -> crate::FieldWriter<'_, CH_GAMMA_RANGE_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CH_GAMMA_RANGE_SPEC, 10, u16>>::new(self, 21)
    }
}
#[doc = "`CH_GAMMA_RANGE%s` register"]
pub struct CH_GAMMA_RANGE_SPEC;
unsafe impl crate::RegisterSpec for CH_GAMMA_RANGE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
