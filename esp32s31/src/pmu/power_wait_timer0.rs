#[doc = "Register `POWER_WAIT_TIMER0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `POWER_WAIT_TIMER0` writer"]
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
    #[doc = "Bits 5:13 - need_des"]
    #[inline(always)]
    pub fn dg_hp_powerdown_timer(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 5) & 0x01ff) as u16)
    }
    #[doc = "Bits 14:22 - need_des"]
    #[inline(always)]
    pub fn dg_hp_powerup_timer(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0x01ff) as u16)
    }
    #[doc = "Bits 23:31 - need_des"]
    #[inline(always)]
    pub fn dg_hp_pd_wait_timer(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 23) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 5:13 - need_des"]
    #[inline(always)]
    pub fn dg_hp_powerdown_timer(
        &mut self,
    ) -> crate::FieldWriter<'_, POWER_WAIT_TIMER0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, POWER_WAIT_TIMER0_SPEC, 9, u16>>::new(self, 5)
    }
    #[doc = "Bits 14:22 - need_des"]
    #[inline(always)]
    pub fn dg_hp_powerup_timer(
        &mut self,
    ) -> crate::FieldWriter<'_, POWER_WAIT_TIMER0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, POWER_WAIT_TIMER0_SPEC, 9, u16>>::new(self, 14)
    }
    #[doc = "Bits 23:31 - need_des"]
    #[inline(always)]
    pub fn dg_hp_pd_wait_timer(
        &mut self,
    ) -> crate::FieldWriter<'_, POWER_WAIT_TIMER0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, POWER_WAIT_TIMER0_SPEC, 9, u16>>::new(self, 23)
    }
}
#[doc = "`POWER_WAIT_TIMER0` register"]
pub struct POWER_WAIT_TIMER0_SPEC;
unsafe impl crate::RegisterSpec for POWER_WAIT_TIMER0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7fbf_dfe0;
}
