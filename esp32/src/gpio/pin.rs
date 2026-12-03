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
    #[doc = "Bit 2 - if set to 0: normal output if set to 1: open drain"]
    #[inline(always)]
    pub fn pad_driver(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 7:9 - if set to 0: GPIO interrupt disable if set to 1: rising edge trigger if set to 2: falling edge trigger if set to 3: any edge trigger if set to 4: low level trigger if set to 5: high level trigger"]
    #[inline(always)]
    pub fn int_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 7) as u8)
    }
    #[doc = "Bit 10 - GPIO wake up enable only available in light sleep"]
    #[inline(always)]
    pub fn wakeup_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:12 - NA"]
    #[inline(always)]
    pub fn config(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bits 13:17 - bit0: APP CPU interrupt enable bit1: APP CPU non-maskable interrupt enable bit3: PRO CPU interrupt enable bit4: PRO CPU non-maskable interrupt enable bit5: SDIO's extent interrupt enable"]
    #[inline(always)]
    pub fn int_ena(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 2 - if set to 0: normal output if set to 1: open drain"]
    #[inline(always)]
    pub fn pad_driver(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 7:9 - if set to 0: GPIO interrupt disable if set to 1: rising edge trigger if set to 2: falling edge trigger if set to 3: any edge trigger if set to 4: low level trigger if set to 5: high level trigger"]
    #[inline(always)]
    pub fn int_type(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 3> {
        <crate::FieldWriter<'_, PIN_SPEC, 3>>::new(self, 7)
    }
    #[doc = "Bit 10 - GPIO wake up enable only available in light sleep"]
    #[inline(always)]
    pub fn wakeup_enable(&mut self) -> crate::BitWriter<'_, PIN_SPEC> {
        <crate::BitWriter<'_, PIN_SPEC>>::new(self, 10)
    }
    #[doc = "Bits 11:12 - NA"]
    #[inline(always)]
    pub fn config(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 2> {
        <crate::FieldWriter<'_, PIN_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bits 13:17 - bit0: APP CPU interrupt enable bit1: APP CPU non-maskable interrupt enable bit3: PRO CPU interrupt enable bit4: PRO CPU non-maskable interrupt enable bit5: SDIO's extent interrupt enable"]
    #[inline(always)]
    pub fn int_ena(&mut self) -> crate::FieldWriter<'_, PIN_SPEC, 5> {
        <crate::FieldWriter<'_, PIN_SPEC, 5>>::new(self, 13)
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
