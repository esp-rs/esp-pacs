#[doc = "Register `APB_SARADC_FSM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_SARADC_FSM` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn saradc_rstb_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn saradc_standby_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn saradc_start_wait(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - sample cycles"]
    #[inline(always)]
    pub fn saradc_sample_cycle(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn saradc_rstb_wait(&mut self) -> crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8> {
        <crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15"]
    #[inline(always)]
    pub fn saradc_standby_wait(&mut self) -> crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8> {
        <crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn saradc_start_wait(&mut self) -> crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8> {
        <crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - sample cycles"]
    #[inline(always)]
    pub fn saradc_sample_cycle(&mut self) -> crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8> {
        <crate::FieldWriter<'_, APB_SARADC_FSM_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`APB_SARADC_FSM` register"]
pub struct APB_SARADC_FSM_SPEC;
unsafe impl crate::RegisterSpec for APB_SARADC_FSM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0208_ff08;
}
