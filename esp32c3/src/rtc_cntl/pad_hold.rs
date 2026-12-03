#[doc = "Register `PAD_HOLD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_HOLD` writer"]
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
    #[doc = "Bit 0 - the hold configure of rtc gpio0"]
    #[inline(always)]
    pub fn gpio_pin0_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - the hold configure of rtc gpio1"]
    #[inline(always)]
    pub fn gpio_pin1_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - the hold configure of rtc gpio2"]
    #[inline(always)]
    pub fn gpio_pin2_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - the hold configure of rtc gpio3"]
    #[inline(always)]
    pub fn gpio_pin3_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - the hold configure of rtc gpio4"]
    #[inline(always)]
    pub fn gpio_pin4_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - the hold configure of rtc gpio5"]
    #[inline(always)]
    pub fn gpio_pin5_hold(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - the hold configure of rtc gpio0"]
    #[inline(always)]
    pub fn gpio_pin0_hold(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - the hold configure of rtc gpio1"]
    #[inline(always)]
    pub fn gpio_pin1_hold(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - the hold configure of rtc gpio2"]
    #[inline(always)]
    pub fn gpio_pin2_hold(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - the hold configure of rtc gpio3"]
    #[inline(always)]
    pub fn gpio_pin3_hold(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - the hold configure of rtc gpio4"]
    #[inline(always)]
    pub fn gpio_pin4_hold(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - the hold configure of rtc gpio5"]
    #[inline(always)]
    pub fn gpio_pin5_hold(&mut self) -> crate::BitWriter<'_, PAD_HOLD_SPEC> {
        <crate::BitWriter<'_, PAD_HOLD_SPEC>>::new(self, 5)
    }
}
#[doc = "`PAD_HOLD` register"]
pub struct PAD_HOLD_SPEC;
unsafe impl crate::RegisterSpec for PAD_HOLD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
