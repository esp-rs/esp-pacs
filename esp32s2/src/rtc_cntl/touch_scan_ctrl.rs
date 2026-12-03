#[doc = "Register `TOUCH_SCAN_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_SCAN_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Denoise resolution. 0: 12-bit; 1: 10-bit; 2: 8-bit; 3: 4-bit."]
    #[inline(always)]
    pub fn touch_denoise_res(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Touch pad 0 will be used to denoise."]
    #[inline(always)]
    pub fn touch_denoise_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 8 - Inactive touch pads connect to 0: HighZ, 1: GND."]
    #[inline(always)]
    pub fn touch_inactive_connection(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Touch pad 14 will be used as shield_pad."]
    #[inline(always)]
    pub fn touch_shield_pad_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bits 10:24 - Pad enable map for touch scan mode."]
    #[inline(always)]
    pub fn touch_scan_pad_map(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x7fff) as u16)
    }
    #[doc = "Bits 25:27 - Touch 14 buffer driver strength."]
    #[inline(always)]
    pub fn touch_bufdrv(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bits 28:31 - Select out one pad as guard_ring."]
    #[inline(always)]
    pub fn touch_out_ring(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Denoise resolution. 0: 12-bit; 1: 10-bit; 2: 8-bit; 3: 4-bit."]
    #[inline(always)]
    pub fn touch_denoise_res(&mut self) -> crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Touch pad 0 will be used to denoise."]
    #[inline(always)]
    pub fn touch_denoise_en(&mut self) -> crate::BitWriter<'_, TOUCH_SCAN_CTRL_SPEC> {
        <crate::BitWriter<'_, TOUCH_SCAN_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 8 - Inactive touch pads connect to 0: HighZ, 1: GND."]
    #[inline(always)]
    pub fn touch_inactive_connection(&mut self) -> crate::BitWriter<'_, TOUCH_SCAN_CTRL_SPEC> {
        <crate::BitWriter<'_, TOUCH_SCAN_CTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Touch pad 14 will be used as shield_pad."]
    #[inline(always)]
    pub fn touch_shield_pad_en(&mut self) -> crate::BitWriter<'_, TOUCH_SCAN_CTRL_SPEC> {
        <crate::BitWriter<'_, TOUCH_SCAN_CTRL_SPEC>>::new(self, 9)
    }
    #[doc = "Bits 10:24 - Pad enable map for touch scan mode."]
    #[inline(always)]
    pub fn touch_scan_pad_map(&mut self) -> crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 15, u16>>::new(self, 10)
    }
    #[doc = "Bits 25:27 - Touch 14 buffer driver strength."]
    #[inline(always)]
    pub fn touch_bufdrv(&mut self) -> crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 3>>::new(self, 25)
    }
    #[doc = "Bits 28:31 - Select out one pad as guard_ring."]
    #[inline(always)]
    pub fn touch_out_ring(&mut self) -> crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 4> {
        <crate::FieldWriter<'_, TOUCH_SCAN_CTRL_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`TOUCH_SCAN_CTRL` register"]
pub struct TOUCH_SCAN_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_SCAN_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xf000_0102;
}
