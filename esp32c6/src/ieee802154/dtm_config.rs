#[doc = "Register `DTM_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DTM_CONFIG` writer"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dtmch_tx_length(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dtm_tx_pld_type(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:21"]
    #[inline(always)]
    pub fn dtm_hop_freq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x3f) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn dtm_contrx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn dtm_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn dtmch_tx_length(&mut self) -> crate::FieldWriter<'_, DTM_CONFIG_SPEC, 8> {
        <crate::FieldWriter<'_, DTM_CONFIG_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:11"]
    #[inline(always)]
    pub fn dtm_tx_pld_type(&mut self) -> crate::FieldWriter<'_, DTM_CONFIG_SPEC, 4> {
        <crate::FieldWriter<'_, DTM_CONFIG_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bits 16:21"]
    #[inline(always)]
    pub fn dtm_hop_freq(&mut self) -> crate::FieldWriter<'_, DTM_CONFIG_SPEC, 6> {
        <crate::FieldWriter<'_, DTM_CONFIG_SPEC, 6>>::new(self, 16)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn dtm_contrx_en(&mut self) -> crate::BitWriter<'_, DTM_CONFIG_SPEC> {
        <crate::BitWriter<'_, DTM_CONFIG_SPEC>>::new(self, 24)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn dtm_on(&mut self) -> crate::BitWriter<'_, DTM_CONFIG_SPEC> {
        <crate::BitWriter<'_, DTM_CONFIG_SPEC>>::new(self, 25)
    }
}
#[doc = "`DTM_CONFIG` register"]
pub struct DTM_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for DTM_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
