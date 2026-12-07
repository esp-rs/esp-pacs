#[doc = "Register `SWFC_CONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SWFC_CONF1` writer"]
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
    #[doc = "Bits 3:7 - When the data amount in Rx-FIFO is less than this register value with uart_sw_flow_con_en set to 1 it will send a Xon char."]
    #[inline(always)]
    pub fn xon_threshold(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x1f) as u8)
    }
    #[doc = "Bits 11:15 - When the data amount in Rx-FIFO is more than this register value with uart_sw_flow_con_en set to 1 it will send a Xoff char."]
    #[inline(always)]
    pub fn xoff_threshold(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 3:7 - When the data amount in Rx-FIFO is less than this register value with uart_sw_flow_con_en set to 1 it will send a Xon char."]
    #[inline(always)]
    pub fn xon_threshold(&mut self) -> crate::FieldWriter<'_, SWFC_CONF1_SPEC, 5> {
        <crate::FieldWriter<'_, SWFC_CONF1_SPEC, 5>>::new(self, 3)
    }
    #[doc = "Bits 11:15 - When the data amount in Rx-FIFO is more than this register value with uart_sw_flow_con_en set to 1 it will send a Xoff char."]
    #[inline(always)]
    pub fn xoff_threshold(&mut self) -> crate::FieldWriter<'_, SWFC_CONF1_SPEC, 5> {
        <crate::FieldWriter<'_, SWFC_CONF1_SPEC, 5>>::new(self, 11)
    }
}
#[doc = "`SWFC_CONF1` register"]
pub struct SWFC_CONF1_SPEC;
unsafe impl crate::RegisterSpec for SWFC_CONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6000;
}
