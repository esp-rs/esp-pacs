#[doc = "Register `RMT_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RMT_CTRL0` writer"]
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
    pub fn sys_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn force_norst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:4 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 3) as u8)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:13 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0xff) as u8)
    }
    #[doc = "Bits 14:21 - need_des"]
    #[inline(always)]
    pub fn clk_div_numerator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 0xff) as u8)
    }
    #[doc = "Bits 22:29 - need_des"]
    #[inline(always)]
    pub fn clk_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0xff) as u8)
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
    pub fn sys_clk_en(&mut self) -> crate::BitWriter<'_, RMT_CTRL0_SPEC> {
        <crate::BitWriter<'_, RMT_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn rst_en(&mut self) -> crate::BitWriter<'_, RMT_CTRL0_SPEC> {
        <crate::BitWriter<'_, RMT_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn force_norst(&mut self) -> crate::BitWriter<'_, RMT_CTRL0_SPEC> {
        <crate::BitWriter<'_, RMT_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:4 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&mut self) -> crate::FieldWriter<'_, RMT_CTRL0_SPEC, 2> {
        <crate::FieldWriter<'_, RMT_CTRL0_SPEC, 2>>::new(self, 3)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, RMT_CTRL0_SPEC> {
        <crate::BitWriter<'_, RMT_CTRL0_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:13 - need_des"]
    #[inline(always)]
    pub fn clk_div_num(&mut self) -> crate::FieldWriter<'_, RMT_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, RMT_CTRL0_SPEC, 8>>::new(self, 6)
    }
    #[doc = "Bits 14:21 - need_des"]
    #[inline(always)]
    pub fn clk_div_numerator(&mut self) -> crate::FieldWriter<'_, RMT_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, RMT_CTRL0_SPEC, 8>>::new(self, 14)
    }
    #[doc = "Bits 22:29 - need_des"]
    #[inline(always)]
    pub fn clk_div_denominator(&mut self) -> crate::FieldWriter<'_, RMT_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, RMT_CTRL0_SPEC, 8>>::new(self, 22)
    }
}
#[doc = "`RMT_CTRL0` register"]
pub struct RMT_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for RMT_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
