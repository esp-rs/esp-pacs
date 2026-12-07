#[doc = "Register `ED_SCAN_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ED_SCAN_CFG` writer"]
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
    pub fn cca_ed_threshold(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn ed_sample_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn dis_ed_power_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn cca_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn ed_rss(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn cca_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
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
    pub fn cca_ed_threshold(&mut self) -> crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn ed_sample_mode(&mut self) -> crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn dis_ed_power_sel(&mut self) -> crate::BitWriter<'_, ED_SCAN_CFG_SPEC> {
        <crate::BitWriter<'_, ED_SCAN_CFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 14:15"]
    #[inline(always)]
    pub fn cca_mode(&mut self) -> crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 2> {
        <crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:23"]
    #[inline(always)]
    pub fn ed_rss(&mut self) -> crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 8> {
        <crate::FieldWriter<'_, ED_SCAN_CFG_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn cca_busy(&mut self) -> crate::BitWriter<'_, ED_SCAN_CFG_SPEC> {
        <crate::BitWriter<'_, ED_SCAN_CFG_SPEC>>::new(self, 24)
    }
}
#[doc = "`ED_SCAN_CFG` register"]
pub struct ED_SCAN_CFG_SPEC;
unsafe impl crate::RegisterSpec for ED_SCAN_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
