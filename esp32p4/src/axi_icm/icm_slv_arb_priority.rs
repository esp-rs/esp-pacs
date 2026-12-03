#[doc = "Register `ICM_SLV_ARB_PRIORITY` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ICM_SLV_ARB_PRIORITY` writer"]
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
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn l2mem_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn flash_mspi_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 15:17"]
    #[inline(always)]
    pub fn psram_mspi_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
    #[doc = "Bits 18:20"]
    #[inline(always)]
    pub fn lcd_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 7) as u8)
    }
    #[doc = "Bits 21:23"]
    #[inline(always)]
    pub fn cam_priority(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 3:5"]
    #[inline(always)]
    pub fn l2mem_priority(&mut self) -> crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 12:14"]
    #[inline(always)]
    pub fn flash_mspi_priority(&mut self) -> crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 15:17"]
    #[inline(always)]
    pub fn psram_mspi_priority(&mut self) -> crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3>>::new(self, 15)
    }
    #[doc = "Bits 18:20"]
    #[inline(always)]
    pub fn lcd_priority(&mut self) -> crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3>>::new(self, 18)
    }
    #[doc = "Bits 21:23"]
    #[inline(always)]
    pub fn cam_priority(&mut self) -> crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3> {
        <crate::FieldWriter<'_, ICM_SLV_ARB_PRIORITY_SPEC, 3>>::new(self, 21)
    }
}
#[doc = "`ICM_SLV_ARB_PRIORITY` register"]
pub struct ICM_SLV_ARB_PRIORITY_SPEC;
unsafe impl crate::RegisterSpec for ICM_SLV_ARB_PRIORITY_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
