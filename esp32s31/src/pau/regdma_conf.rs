#[doc = "Register `REGDMA_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGDMA_CONF` writer"]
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
    #[doc = "Bits 0:2 - backup error type"]
    #[inline(always)]
    pub fn flow_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 4 - backup direction(reg to mem / mem to reg)"]
    #[inline(always)]
    pub fn to_mem(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:8 - Link select"]
    #[inline(always)]
    pub fn link_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x0f) as u8)
    }
    #[doc = "Bit 10 - mac sw backup direction(reg to mem / mem to reg)"]
    #[inline(always)]
    pub fn to_mem_mac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - mac hw/sw select"]
    #[inline(always)]
    pub fn sel_mac(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 3 - backup start signal"]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, REGDMA_CONF_SPEC> {
        <crate::BitWriter<'_, REGDMA_CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - backup direction(reg to mem / mem to reg)"]
    #[inline(always)]
    pub fn to_mem(&mut self) -> crate::BitWriter<'_, REGDMA_CONF_SPEC> {
        <crate::BitWriter<'_, REGDMA_CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:8 - Link select"]
    #[inline(always)]
    pub fn link_sel(&mut self) -> crate::FieldWriter<'_, REGDMA_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, REGDMA_CONF_SPEC, 4>>::new(self, 5)
    }
    #[doc = "Bit 9 - mac sw backup start signal"]
    #[inline(always)]
    pub fn start_mac(&mut self) -> crate::BitWriter<'_, REGDMA_CONF_SPEC> {
        <crate::BitWriter<'_, REGDMA_CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - mac sw backup direction(reg to mem / mem to reg)"]
    #[inline(always)]
    pub fn to_mem_mac(&mut self) -> crate::BitWriter<'_, REGDMA_CONF_SPEC> {
        <crate::BitWriter<'_, REGDMA_CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - mac hw/sw select"]
    #[inline(always)]
    pub fn sel_mac(&mut self) -> crate::BitWriter<'_, REGDMA_CONF_SPEC> {
        <crate::BitWriter<'_, REGDMA_CONF_SPEC>>::new(self, 11)
    }
}
#[doc = "`REGDMA_CONF` register"]
pub struct REGDMA_CONF_SPEC;
unsafe impl crate::RegisterSpec for REGDMA_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
