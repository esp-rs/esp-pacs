#[doc = "Register `MEM_AUX_CTRL_3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_AUX_CTRL_3` writer"]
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
    #[doc = "Bits 0:13 - this field configures the mem_aux of sharp y line buffer memory"]
    #[inline(always)]
    pub fn sharp_matrix_y_mem_aux_ctrl(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
    #[doc = "Bits 16:29 - this field configures the mem_aux of demosaic line buffer memory"]
    #[inline(always)]
    pub fn demosaic_matrix_mem_aux_ctrl(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - this field configures the mem_aux of sharp y line buffer memory"]
    #[inline(always)]
    pub fn sharp_matrix_y_mem_aux_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, MEM_AUX_CTRL_3_SPEC, 14, u16> {
        <crate::FieldWriter<'_, MEM_AUX_CTRL_3_SPEC, 14, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:29 - this field configures the mem_aux of demosaic line buffer memory"]
    #[inline(always)]
    pub fn demosaic_matrix_mem_aux_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, MEM_AUX_CTRL_3_SPEC, 14, u16> {
        <crate::FieldWriter<'_, MEM_AUX_CTRL_3_SPEC, 14, u16>>::new(self, 16)
    }
}
#[doc = "`MEM_AUX_CTRL_3` register"]
pub struct MEM_AUX_CTRL_3_SPEC;
unsafe impl crate::RegisterSpec for MEM_AUX_CTRL_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1320_1320;
}
