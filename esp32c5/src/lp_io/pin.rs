#[doc = "Register `PIN%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PIN%s` writer"]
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
    #[doc = "Bits 0:1 - Configures whether or not to synchronize GPIO input data on either edge of LP IO MUX operating clock for the second-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync2_bypass(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Configures to select the pin dirve mode of GPIO0.\\\\ 0: Normal output\\\\ 1: Open drain output\\\\"]
    #[inline(always)]
    pub fn pad_driver(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - Configures whether or not to synchronize GPIO input data on either edge of LP IO MUX operating clock for the first-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync1_bypass(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bits 7:9 - Configures GPIO0 interrupt type.\\\\ 0: GPIO interrupt disabled \\\\ 1: Rising edge trigger \\\\ 2: Falling edge trigger \\\\ 3: Any edge trigger \\\\ 4: Low level trigger \\\\ 5: High level trigger \\\\"]
    #[inline(always)]
    pub fn int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bit 10 - Configures whether or not to enable GPIO0 wake-up function.\\\\ 0: Not enable\\\\ 1: Enable\\\\ This function is disabled when PD_LP_PERI is powered off.\\\\"]
    #[inline(always)]
    pub fn wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures whether or not to synchronize GPIO input data on either edge of LP IO MUX operating clock for the second-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync2_bypass(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 2> {
        <crate::FieldWriter<'_, PIN_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Configures to select the pin dirve mode of GPIO0.\\\\ 0: Normal output\\\\ 1: Open drain output\\\\"]
    #[inline(always)]
    pub fn pad_driver(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - Configures whether or not to synchronize GPIO input data on either edge of LP IO MUX operating clock for the first-level synchronization.\\\\ 0: Not synchronize\\\\ 1: Synchronize on falling edge\\\\ 2: Synchronize on rising edge\\\\ 3: Synchronize on rising edge\\\\"]
    #[inline(always)]
    pub fn sync1_bypass(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 2> {
        <crate::FieldWriter<'_, PIN_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bit 5 - Configures whether or not to clear the edge wake-up status of GPIO0 ~ GPIO7.\\\\ - bit0 ~ bit7 are corresponding to GPIO0 ~ GPIO7. - If the value 1 is written to a bit here, the edge wake-up status of corresponding GPIO will be cleared."]
    #[inline(always)]
    pub fn edge_wakeup_clr(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 7:9 - Configures GPIO0 interrupt type.\\\\ 0: GPIO interrupt disabled \\\\ 1: Rising edge trigger \\\\ 2: Falling edge trigger \\\\ 3: Any edge trigger \\\\ 4: Low level trigger \\\\ 5: High level trigger \\\\"]
    #[inline(always)]
    pub fn int_type(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 3> {
        <crate::FieldWriter<'_, PIN_SPEC, 3>>::new(self, 7)
    }
    #[doc = "Bit 10 - Configures whether or not to enable GPIO0 wake-up function.\\\\ 0: Not enable\\\\ 1: Enable\\\\ This function is disabled when PD_LP_PERI is powered off.\\\\"]
    #[inline(always)]
    pub fn wakeup_enable(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 10)
    }
}
#[doc = "`PIN%s` register"]
pub struct PIN_SPEC;
unsafe impl crate::RegisterSpec for PIN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
