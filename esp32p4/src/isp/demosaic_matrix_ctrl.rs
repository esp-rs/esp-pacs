#[doc = "Register `DEMOSAIC_MATRIX_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DEMOSAIC_MATRIX_CTRL` writer"]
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
    #[doc = "Bits 0:7 - matrix tail pixen low level threshold, should not to large to prevent expanding to next frame, only reg_demosaic_tail_pixen_pulse_th!=0 and reg_demosaic_tail_pixen_pulse_tl!=0 and reg_demosaic_tail_pixen_pulse_th < reg_demosaic_tail_pixen_pulse_tl will enable tail pulse function"]
    #[inline(always)]
    pub fn demosaic_tail_pixen_pulse_tl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - matrix tail pixen high level threshold, must < hnum-1, only reg_demosaic_tail_pixen_pulse_th!=0 and reg_demosaic_tail_pixen_pulse_tl!=0 and reg_demosaic_tail_pixen_pulse_th < reg_demosaic_tail_pixen_pulse_tl will enable tail pulse function"]
    #[inline(always)]
    pub fn demosaic_tail_pixen_pulse_th(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - this field configures demosaic matrix padding data"]
    #[inline(always)]
    pub fn demosaic_padding_data(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 24 - this bit configures the padding mode of demosaic matrix. 0: use pixel in image to do padding 1: use reg_padding_data to do padding"]
    #[inline(always)]
    pub fn demosaic_padding_mode(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:7 - matrix tail pixen low level threshold, should not to large to prevent expanding to next frame, only reg_demosaic_tail_pixen_pulse_th!=0 and reg_demosaic_tail_pixen_pulse_tl!=0 and reg_demosaic_tail_pixen_pulse_th < reg_demosaic_tail_pixen_pulse_tl will enable tail pulse function"]
    #[inline(always)]
    pub fn demosaic_tail_pixen_pulse_tl(
        &mut self,
    ) -> crate::FieldWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - matrix tail pixen high level threshold, must < hnum-1, only reg_demosaic_tail_pixen_pulse_th!=0 and reg_demosaic_tail_pixen_pulse_tl!=0 and reg_demosaic_tail_pixen_pulse_th < reg_demosaic_tail_pixen_pulse_tl will enable tail pulse function"]
    #[inline(always)]
    pub fn demosaic_tail_pixen_pulse_th(
        &mut self,
    ) -> crate::FieldWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - this field configures demosaic matrix padding data"]
    #[inline(always)]
    pub fn demosaic_padding_data(
        &mut self,
    ) -> crate::FieldWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC, 8> {
        <crate::FieldWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 24 - this bit configures the padding mode of demosaic matrix. 0: use pixel in image to do padding 1: use reg_padding_data to do padding"]
    #[inline(always)]
    pub fn demosaic_padding_mode(&mut self) -> crate::BitWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC> {
        <crate::BitWriter<'_, DEMOSAIC_MATRIX_CTRL_SPEC>>::new(self, 24)
    }
}
#[doc = "`DEMOSAIC_MATRIX_CTRL` register"]
pub struct DEMOSAIC_MATRIX_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DEMOSAIC_MATRIX_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
