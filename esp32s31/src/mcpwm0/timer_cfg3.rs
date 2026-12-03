#[doc = "Register `TIMER%s_CFG3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIMER%s_CFG3` writer"]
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
    #[doc = "Bits 0:15 - Configures the timestamp b shadow of PWM timer%s"]
    #[inline(always)]
    pub fn timer_b(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:17 - Configures the update method for active register of PWM timer%s timestamp b.\\\\0: Immediate\\\\1: TEZ\\\\2: Sync\\\\3: TEZ or sync\\\\TEZ here and below means timer equal zero event"]
    #[inline(always)]
    pub fn timer_b_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bit 18 - Configures the direction of the timer when timer%s value equal b value for event trigger.\\\\0: up \\\\1: down"]
    #[inline(always)]
    pub fn timer_b_dir(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures the timestamp b shadow of PWM timer%s"]
    #[inline(always)]
    pub fn timer_b(&mut self) -> crate::FieldWriter<'_, TIMER_CFG3_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TIMER_CFG3_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:17 - Configures the update method for active register of PWM timer%s timestamp b.\\\\0: Immediate\\\\1: TEZ\\\\2: Sync\\\\3: TEZ or sync\\\\TEZ here and below means timer equal zero event"]
    #[inline(always)]
    pub fn timer_b_upmethod(&mut self) -> crate::FieldWriter<'_, TIMER_CFG3_SPEC, 2> {
        <crate::FieldWriter<'_, TIMER_CFG3_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bit 18 - Configures the direction of the timer when timer%s value equal b value for event trigger.\\\\0: up \\\\1: down"]
    #[inline(always)]
    pub fn timer_b_dir(&mut self) -> crate::BitWriter<'_, TIMER_CFG3_SPEC> {
        <crate::BitWriter<'_, TIMER_CFG3_SPEC>>::new(self, 18)
    }
}
#[doc = "`TIMER%s_CFG3` register"]
pub struct TIMER_CFG3_SPEC;
unsafe impl crate::RegisterSpec for TIMER_CFG3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
