#[doc = "Register `TX_CS_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CS_CFG` writer"]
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
    #[doc = "Bits 0:15 - configure the delay between data tx end and tx_cs_o posedge"]
    #[inline(always)]
    pub fn tx_cs_stop_delay(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - configure the delay between tx_cs_o negedge and data tx start"]
    #[inline(always)]
    pub fn tx_cs_start_delay(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - configure the delay between data tx end and tx_cs_o posedge"]
    #[inline(always)]
    pub fn tx_cs_stop_delay(&mut self) -> crate::FieldWriter<'_, TX_CS_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TX_CS_CFG_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - configure the delay between tx_cs_o negedge and data tx start"]
    #[inline(always)]
    pub fn tx_cs_start_delay(&mut self) -> crate::FieldWriter<'_, TX_CS_CFG_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TX_CS_CFG_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`TX_CS_CFG` register"]
pub struct TX_CS_CFG_SPEC;
unsafe impl crate::RegisterSpec for TX_CS_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
