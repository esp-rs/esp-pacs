#[doc = "Register `SCAN_CTRL2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCAN_CTRL2` writer"]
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
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn freq_scan_cnt_rise(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 6:21 - need_des"]
    #[inline(always)]
    pub fn touch_timeout_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 6) & 0xffff) as u16)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn touch_timeout_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn touch_out_ring(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x0f) as u8)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn freq_scan_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn freq_scan_cnt_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - need_des"]
    #[inline(always)]
    pub fn freq_scan_cnt_rise(&mut self) -> crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 6:21 - need_des"]
    #[inline(always)]
    pub fn touch_timeout_num(&mut self) -> crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 16, u16>>::new(self, 6)
    }
    #[doc = "Bit 22 - need_des"]
    #[inline(always)]
    pub fn touch_timeout_en(&mut self) -> crate::BitWriter<'_, SCAN_CTRL2_SPEC> {
        <crate::BitWriter<'_, SCAN_CTRL2_SPEC>>::new(self, 22)
    }
    #[doc = "Bits 23:26 - need_des"]
    #[inline(always)]
    pub fn touch_out_ring(&mut self) -> crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 4> {
        <crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 4>>::new(self, 23)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn freq_scan_en(&mut self) -> crate::BitWriter<'_, SCAN_CTRL2_SPEC> {
        <crate::BitWriter<'_, SCAN_CTRL2_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:29 - need_des"]
    #[inline(always)]
    pub fn freq_scan_cnt_limit(&mut self) -> crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 2> {
        <crate::FieldWriter<'_, SCAN_CTRL2_SPEC, 2>>::new(self, 28)
    }
}
#[doc = "`SCAN_CTRL2` register"]
pub struct SCAN_CTRL2_SPEC;
unsafe impl crate::RegisterSpec for SCAN_CTRL2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x37bf_ffc1;
}
