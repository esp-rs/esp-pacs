#[doc = "Register `A_RC_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `A_RC_CONF0` writer"]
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
    #[doc = "Bits 0:5 - Configures video A frame level initial luma QP value."]
    #[inline(always)]
    pub fn a_qp(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:21 - Configures video A parameter U value. U = int((float) u << 8)."]
    #[inline(always)]
    pub fn a_rate_ctrl_u(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 6) & 0xffff) as u16)
    }
    #[doc = "Bit 22 - Configures video A whether or not to open macro block rate ctrl.\\\\1:Open the macro block rate ctrl\\\\1:Close the macro block rate ctrl."]
    #[inline(always)]
    pub fn a_mb_rate_ctrl_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures video A frame level initial luma QP value."]
    #[inline(always)]
    pub fn a_qp(&mut self) -> crate::FieldWriter<'_, A_RC_CONF0_SPEC, 6> {
        <crate::FieldWriter<'_, A_RC_CONF0_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:21 - Configures video A parameter U value. U = int((float) u << 8)."]
    #[inline(always)]
    pub fn a_rate_ctrl_u(&mut self) -> crate::FieldWriter<'_, A_RC_CONF0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, A_RC_CONF0_SPEC, 16, u16>>::new(self, 6)
    }
    #[doc = "Bit 22 - Configures video A whether or not to open macro block rate ctrl.\\\\1:Open the macro block rate ctrl\\\\1:Close the macro block rate ctrl."]
    #[inline(always)]
    pub fn a_mb_rate_ctrl_en(&mut self) -> crate::BitWriter<'_, A_RC_CONF0_SPEC> {
        <crate::BitWriter<'_, A_RC_CONF0_SPEC>>::new(self, 22)
    }
}
#[doc = "`A_RC_CONF0` register"]
pub struct A_RC_CONF0_SPEC;
unsafe impl crate::RegisterSpec for A_RC_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
