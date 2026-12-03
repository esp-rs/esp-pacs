#[doc = "Register `SWFC_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SWFC_CONF0` writer"]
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
    #[doc = "Bits 0:8 - When the number of data bytes in RX FIFO is more than this register's value with UART_SW_FLOW_CON_EN set to 1, the transmitter sends an XOFF character."]
    #[inline(always)]
    pub fn xoff_threshold(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bits 9:16 - This register stores the XOFF flow control character."]
    #[inline(always)]
    pub fn xoff_char(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - When the number of data bytes in RX FIFO is more than this register's value with UART_SW_FLOW_CON_EN set to 1, the transmitter sends an XOFF character."]
    #[inline(always)]
    pub fn xoff_threshold(&mut self) -> crate::FieldWriter<'_, SWFC_CONF0_SPEC, 9, u16> {
        <crate::FieldWriter<'_, SWFC_CONF0_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bits 9:16 - This register stores the XOFF flow control character."]
    #[inline(always)]
    pub fn xoff_char(&mut self) -> crate::FieldWriter<'_, SWFC_CONF0_SPEC, 8> {
        <crate::FieldWriter<'_, SWFC_CONF0_SPEC, 8>>::new(self, 9)
    }
}
#[doc = "`SWFC_CONF0` register"]
pub struct SWFC_CONF0_SPEC;
unsafe impl crate::RegisterSpec for SWFC_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x26e0;
}
