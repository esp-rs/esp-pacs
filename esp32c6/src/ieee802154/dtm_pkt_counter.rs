#[doc = "Register `DTM_PKT_COUNTER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DTM_PKT_COUNTER` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn dtm_txrx_pkt_count(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn dtm_crc_err_pkt_count(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn dtm_txrx_pkt_count(&mut self) -> crate::FieldWriter<'_, DTM_PKT_COUNTER_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DTM_PKT_COUNTER_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn dtm_crc_err_pkt_count(
        &mut self,
    ) -> crate::FieldWriter<'_, DTM_PKT_COUNTER_SPEC, 16, u16> {
        <crate::FieldWriter<'_, DTM_PKT_COUNTER_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`DTM_PKT_COUNTER` register"]
pub struct DTM_PKT_COUNTER_SPEC;
unsafe impl crate::RegisterSpec for DTM_PKT_COUNTER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
