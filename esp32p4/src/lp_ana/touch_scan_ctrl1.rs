#[doc = "Register `TOUCH_SCAN_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_SCAN_CTRL1` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn touch_shield_pad_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn touch_inactive_connection(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:16 - need_des"]
    #[inline(always)]
    pub fn touch_scan_pad_map(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x7fff) as u16)
    }
    #[doc = "Bits 17:31 - need_des"]
    #[inline(always)]
    pub fn touch_xpd_wait(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x7fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn touch_shield_pad_en(&mut self) -> crate::BitWriter<'_, TOUCH_SCAN_CTRL1_SPEC> {
        <crate::BitWriter<'_, TOUCH_SCAN_CTRL1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn touch_inactive_connection(&mut self) -> crate::BitWriter<'_, TOUCH_SCAN_CTRL1_SPEC> {
        <crate::BitWriter<'_, TOUCH_SCAN_CTRL1_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:16 - need_des"]
    #[inline(always)]
    pub fn touch_scan_pad_map(&mut self) -> crate::FieldWriter<'_, TOUCH_SCAN_CTRL1_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_SCAN_CTRL1_SPEC, 15, u16>>::new(self, 2)
    }
    #[doc = "Bits 17:31 - need_des"]
    #[inline(always)]
    pub fn touch_xpd_wait(&mut self) -> crate::FieldWriter<'_, TOUCH_SCAN_CTRL1_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_SCAN_CTRL1_SPEC, 15, u16>>::new(self, 17)
    }
}
#[doc = "`TOUCH_SCAN_CTRL1` register"]
pub struct TOUCH_SCAN_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_SCAN_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0008_0000;
}
