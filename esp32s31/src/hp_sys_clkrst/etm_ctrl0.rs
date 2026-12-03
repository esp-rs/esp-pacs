#[doc = "Register `ETM_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ETM_CTRL0` writer"]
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
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn force_norst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:5 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn apb_clk_en(&mut self) -> crate::BitWriter<'_, ETM_CTRL0_SPEC> {
        <crate::BitWriter<'_, ETM_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn rst_en(&mut self) -> crate::BitWriter<'_, ETM_CTRL0_SPEC> {
        <crate::BitWriter<'_, ETM_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn force_norst(&mut self) -> crate::BitWriter<'_, ETM_CTRL0_SPEC> {
        <crate::BitWriter<'_, ETM_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&mut self) -> crate::FieldWriter<'_, ETM_CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, ETM_CTRL0_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, ETM_CTRL0_SPEC> {
        <crate::BitWriter<'_, ETM_CTRL0_SPEC>>::new(self, 6)
    }
}
#[doc = "`ETM_CTRL0` register"]
pub struct ETM_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for ETM_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x40;
}
