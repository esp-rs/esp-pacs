#[doc = "Register `FREQ1_SCAN_PARA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FREQ1_SCAN_PARA` writer"]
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
    #[doc = "Bits 0:6 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_dcap_lpf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:8 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_dres_lpf(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 3) as u8)
    }
    #[doc = "Bits 9:12 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_drv_ls(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 0x0f) as u8)
    }
    #[doc = "Bits 13:17 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_drv_hs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0x1f) as u8)
    }
    #[doc = "Bits 18:22 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_dbias(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_buf_sel_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_dcap_lpf(&mut self) -> crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 7> {
        <crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:8 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_dres_lpf(&mut self) -> crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 2> {
        <crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 2>>::new(self, 7)
    }
    #[doc = "Bits 9:12 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_drv_ls(&mut self) -> crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 4> {
        <crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 4>>::new(self, 9)
    }
    #[doc = "Bits 13:17 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_drv_hs(&mut self) -> crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 5> {
        <crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 5>>::new(self, 13)
    }
    #[doc = "Bits 18:22 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_dbias(&mut self) -> crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 5> {
        <crate::FieldWriter<'_, FREQ1_SCAN_PARA_SPEC, 5>>::new(self, 18)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn touch_freq1_buf_sel_en(&mut self) -> crate::BitWriter<'_, FREQ1_SCAN_PARA_SPEC> {
        <crate::BitWriter<'_, FREQ1_SCAN_PARA_SPEC>>::new(self, 23)
    }
}
#[doc = "`FREQ1_SCAN_PARA` register"]
pub struct FREQ1_SCAN_PARA_SPEC;
unsafe impl crate::RegisterSpec for FREQ1_SCAN_PARA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0080_0000;
}
