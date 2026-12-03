#[doc = "Register `REGDMA_BKP_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REGDMA_BKP_CONF` writer"]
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
    #[doc = "Bits 0:6 - Link read_interval"]
    #[inline(always)]
    pub fn read_interval(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:16 - link wait timeout threshold"]
    #[inline(always)]
    pub fn link_tout_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 7) & 0x03ff) as u16)
    }
    #[doc = "Bits 17:21 - burst limit"]
    #[inline(always)]
    pub fn burst_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x1f) as u8)
    }
    #[doc = "Bits 22:31 - Backup timeout threshold"]
    #[inline(always)]
    pub fn backup_tout_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - Link read_interval"]
    #[inline(always)]
    pub fn read_interval(&mut self) -> crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 7> {
        <crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:16 - link wait timeout threshold"]
    #[inline(always)]
    pub fn link_tout_thres(&mut self) -> crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 10, u16>>::new(self, 7)
    }
    #[doc = "Bits 17:21 - burst limit"]
    #[inline(always)]
    pub fn burst_limit(&mut self) -> crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 5> {
        <crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 5>>::new(self, 17)
    }
    #[doc = "Bits 22:31 - Backup timeout threshold"]
    #[inline(always)]
    pub fn backup_tout_thres(&mut self) -> crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 10, u16> {
        <crate::FieldWriter<'_, REGDMA_BKP_CONF_SPEC, 10, u16>>::new(self, 22)
    }
}
#[doc = "`REGDMA_BKP_CONF` register"]
pub struct REGDMA_BKP_CONF_SPEC;
unsafe impl crate::RegisterSpec for REGDMA_BKP_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x7d10_1920;
}
