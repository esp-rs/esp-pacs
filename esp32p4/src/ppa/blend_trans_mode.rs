#[doc = "Register `BLEND_TRANS_MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEND_TRANS_MODE` writer"]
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
    #[doc = "Bit 0 - Set this bit to enable alpha blending."]
    #[inline(always)]
    pub fn blend_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to bypass blender. Then background date would be output."]
    #[inline(always)]
    pub fn blend_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This bit is used to enable fix pixel filling. When this mode is enable only Tx channel is work and the output pixel is configured by PPA_OUT_FIX_PIXEL."]
    #[inline(always)]
    pub fn blend_fix_pixel_fill_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - write 1 then write 0 to reset blending engine."]
    #[inline(always)]
    pub fn blend_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bits 5:6 - unused ! Configures blend tx interface. 0: dma2d only, 1: le_enc only, 2: dma2d and ls_enc"]
    #[inline(always)]
    pub fn blend_tx_inf_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to enable alpha blending."]
    #[inline(always)]
    pub fn blend_en(&mut self) -> crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to bypass blender. Then background date would be output."]
    #[inline(always)]
    pub fn blend_bypass(&mut self) -> crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - This bit is used to enable fix pixel filling. When this mode is enable only Tx channel is work and the output pixel is configured by PPA_OUT_FIX_PIXEL."]
    #[inline(always)]
    pub fn blend_fix_pixel_fill_en(&mut self) -> crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to update the transfer mode. Only the bit is set the transfer mode is valid."]
    #[inline(always)]
    pub fn update(&mut self) -> crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - write 1 then write 0 to reset blending engine."]
    #[inline(always)]
    pub fn blend_rst(&mut self) -> crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC> {
        <crate::BitWriter<'_, BLEND_TRANS_MODE_SPEC>>::new(self, 4)
    }
    #[doc = "Bits 5:6 - unused ! Configures blend tx interface. 0: dma2d only, 1: le_enc only, 2: dma2d and ls_enc"]
    #[inline(always)]
    pub fn blend_tx_inf_sel(&mut self) -> crate::FieldWriter<'_, BLEND_TRANS_MODE_SPEC, 2> {
        <crate::FieldWriter<'_, BLEND_TRANS_MODE_SPEC, 2>>::new(self, 5)
    }
}
#[doc = "`BLEND_TRANS_MODE` register"]
pub struct BLEND_TRANS_MODE_SPEC;
unsafe impl crate::RegisterSpec for BLEND_TRANS_MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
