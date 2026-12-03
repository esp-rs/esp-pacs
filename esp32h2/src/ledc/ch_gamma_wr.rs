#[doc = "Register `CH%s_GAMMA_WR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%s_GAMMA_WR` writer"]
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
    #[doc = "Bit 0 - Ledc ch%s gamma duty inc of current ram write address.This register is used to increase or decrease the duty of output signal on channel %s. 1: Increase 0: Decrease."]
    #[inline(always)]
    pub fn ch_gamma_duty_inc(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:10 - Ledc ch%s gamma duty cycle of current ram write address.The duty will change every LEDC_CH%s_GAMMA_DUTY_CYCLE on channel %s."]
    #[inline(always)]
    pub fn ch_gamma_duty_cycle(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0x03ff) as u16)
    }
    #[doc = "Bits 11:20 - Ledc ch%s gamma scale of current ram write address.This register is used to configure the changing step scale of duty on channel %s."]
    #[inline(always)]
    pub fn ch_gamma_scale(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x03ff) as u16)
    }
    #[doc = "Bits 21:30 - Ledc ch%s gamma duty num of current ram write address.This register is used to control the number of times the duty cycle will be changed."]
    #[inline(always)]
    pub fn ch_gamma_duty_num(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bit 0 - Ledc ch%s gamma duty inc of current ram write address.This register is used to increase or decrease the duty of output signal on channel %s. 1: Increase 0: Decrease."]
    #[inline(always)]
    pub fn ch_gamma_duty_inc(&mut self) -> crate::BitWriter<'_, CH_GAMMA_WR_SPEC> {
        <crate::BitWriter<'_, CH_GAMMA_WR_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:10 - Ledc ch%s gamma duty cycle of current ram write address.The duty will change every LEDC_CH%s_GAMMA_DUTY_CYCLE on channel %s."]
    #[inline(always)]
    pub fn ch_gamma_duty_cycle(&mut self) -> crate::FieldWriter<'_, CH_GAMMA_WR_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CH_GAMMA_WR_SPEC, 10, u16>>::new(self, 1)
    }
    #[doc = "Bits 11:20 - Ledc ch%s gamma scale of current ram write address.This register is used to configure the changing step scale of duty on channel %s."]
    #[inline(always)]
    pub fn ch_gamma_scale(&mut self) -> crate::FieldWriter<'_, CH_GAMMA_WR_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CH_GAMMA_WR_SPEC, 10, u16>>::new(self, 11)
    }
    #[doc = "Bits 21:30 - Ledc ch%s gamma duty num of current ram write address.This register is used to control the number of times the duty cycle will be changed."]
    #[inline(always)]
    pub fn ch_gamma_duty_num(&mut self) -> crate::FieldWriter<'_, CH_GAMMA_WR_SPEC, 10, u16> {
        <crate::FieldWriter<'_, CH_GAMMA_WR_SPEC, 10, u16>>::new(self, 21)
    }
}
#[doc = "`CH%s_GAMMA_WR` register"]
pub struct CH_GAMMA_WR_SPEC;
unsafe impl crate::RegisterSpec for CH_GAMMA_WR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
