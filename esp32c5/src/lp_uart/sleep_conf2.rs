#[doc = "Register `SLEEP_CONF2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLEEP_CONF2` writer"]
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
    #[doc = "Bits 0:9 - Configures the number of RXD edge changes to wake up the chip in wakeup mode 0."]
    #[inline(always)]
    pub fn active_threshold(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 13:17 - Configures the number of received data bytes to wake up the chip in wakeup mode 1."]
    #[inline(always)]
    pub fn rx_wake_up_thrhd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x1f) as u8)
    }
    #[doc = "Bits 18:20 - Configures the number of wakeup characters."]
    #[inline(always)]
    pub fn wk_char_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bits 21:25 - Configures whether or not to mask wakeup characters.\\\\ 0: Not mask\\\\ 1: Mask\\\\"]
    #[inline(always)]
    pub fn wk_char_mask(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0x1f) as u8)
    }
    #[doc = "Bits 26:27 - Configures which wakeup mode to select.\\\\ 0: Mode 0\\\\ 1: Mode 1\\\\ 2: Mode 2\\\\ 3: Mode 3\\\\"]
    #[inline(always)]
    pub fn wk_mode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Configures the number of RXD edge changes to wake up the chip in wakeup mode 0."]
    #[inline(always)]
    pub fn active_threshold(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 10, u16> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 13:17 - Configures the number of received data bytes to wake up the chip in wakeup mode 1."]
    #[inline(always)]
    pub fn rx_wake_up_thrhd(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5>>::new(self, 13)
    }
    #[doc = "Bits 18:20 - Configures the number of wakeup characters."]
    #[inline(always)]
    pub fn wk_char_num(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 3> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 3>>::new(self, 18)
    }
    #[doc = "Bits 21:25 - Configures whether or not to mask wakeup characters.\\\\ 0: Not mask\\\\ 1: Mask\\\\"]
    #[inline(always)]
    pub fn wk_char_mask(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 5>>::new(self, 21)
    }
    #[doc = "Bits 26:27 - Configures which wakeup mode to select.\\\\ 0: Mode 0\\\\ 1: Mode 1\\\\ 2: Mode 2\\\\ 3: Mode 3\\\\"]
    #[inline(always)]
    pub fn wk_mode_sel(&mut self) -> crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 2> {
        <crate::FieldWriter<'_, SLEEP_CONF2_SPEC, 2>>::new(self, 26)
    }
}
#[doc = "`SLEEP_CONF2` register"]
pub struct SLEEP_CONF2_SPEC;
unsafe impl crate::RegisterSpec for SLEEP_CONF2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0014_20f0;
}
