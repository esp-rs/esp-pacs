#[doc = "Register `GPSPI3_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GPSPI3_CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CLK_SRC_SEL {
    #[doc = "0: XTAL_CLK."]
    Xtal   = 0,
    #[doc = "1: RC_FAST_CLK."]
    RcFast = 1,
    #[doc = "2: BBPLL_CLK."]
    Bbpll  = 2,
}
impl From<CLK_SRC_SEL> for u8 {
    #[inline(always)]
    fn from(variant: CLK_SRC_SEL) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for CLK_SRC_SEL {
    type Ux = u8;
}
impl crate::IsEnum for CLK_SRC_SEL {}
impl crate::FieldReader<CLK_SRC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<CLK_SRC_SEL> {
        match self.bits {
            0 => Some(CLK_SRC_SEL::Xtal),
            1 => Some(CLK_SRC_SEL::RcFast),
            2 => Some(CLK_SRC_SEL::Bbpll),
            _ => None,
        }
    }
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn is_xtal(&self) -> bool {
        *self == CLK_SRC_SEL::Xtal
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn is_rc_fast(&self) -> bool {
        *self == CLK_SRC_SEL::RcFast
    }
    #[doc = "BBPLL_CLK."]
    #[inline(always)]
    pub fn is_bbpll(&self) -> bool {
        *self == CLK_SRC_SEL::Bbpll
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, CLK_SRC_SEL>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "XTAL_CLK."]
    #[inline(always)]
    pub fn xtal(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Xtal)
    }
    #[doc = "RC_FAST_CLK."]
    #[inline(always)]
    pub fn rc_fast(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::RcFast)
    }
    #[doc = "BBPLL_CLK."]
    #[inline(always)]
    pub fn bbpll(self) -> &'a mut REG::W {
        self.variant(CLK_SRC_SEL::Bbpll)
    }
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
    pub fn clk_src_sel(&self) -> crate::FieldReader<CLK_SRC_SEL> {
        <crate::FieldReader<CLK_SRC_SEL>>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn hs_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 7:14 - need_des"]
    #[inline(always)]
    pub fn hs_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0xff) as u8)
    }
    #[doc = "Bits 15:22 - need_des"]
    #[inline(always)]
    pub fn mst_clk_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0xff) as u8)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn mst_clk_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn sys_clk_en(&mut self) -> crate::BitWriter<'_, GPSPI3_CTRL0_SPEC> {
        <crate::BitWriter<'_, GPSPI3_CTRL0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn apb_clk_en(&mut self) -> crate::BitWriter<'_, GPSPI3_CTRL0_SPEC> {
        <crate::BitWriter<'_, GPSPI3_CTRL0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn rst_en(&mut self) -> crate::BitWriter<'_, GPSPI3_CTRL0_SPEC> {
        <crate::BitWriter<'_, GPSPI3_CTRL0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn force_norst(&mut self) -> crate::BitWriter<'_, GPSPI3_CTRL0_SPEC> {
        <crate::BitWriter<'_, GPSPI3_CTRL0_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - need_des"]
    #[inline(always)]
    pub fn clk_src_sel(&mut self) -> crate::FieldWriter<'_, GPSPI3_CTRL0_SPEC, 2, CLK_SRC_SEL> {
        <crate::FieldWriter<'_, GPSPI3_CTRL0_SPEC, 2, CLK_SRC_SEL>>::new(self, 4)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn hs_clk_en(&mut self) -> crate::BitWriter<'_, GPSPI3_CTRL0_SPEC> {
        <crate::BitWriter<'_, GPSPI3_CTRL0_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 7:14 - need_des"]
    #[inline(always)]
    pub fn hs_clk_div_num(&mut self) -> crate::FieldWriter<'_, GPSPI3_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, GPSPI3_CTRL0_SPEC, 8>>::new(self, 7)
    }
    #[doc = "Bits 15:22 - need_des"]
    #[inline(always)]
    pub fn mst_clk_div_num(&mut self) -> crate::FieldWriter<'_, GPSPI3_CTRL0_SPEC, 8> {
        <crate::FieldWriter<'_, GPSPI3_CTRL0_SPEC, 8>>::new(self, 15)
    }
    #[doc = "Bit 23 - need_des"]
    #[inline(always)]
    pub fn mst_clk_en(&mut self) -> crate::BitWriter<'_, GPSPI3_CTRL0_SPEC> {
        <crate::BitWriter<'_, GPSPI3_CTRL0_SPEC>>::new(self, 23)
    }
}
#[doc = "`GPSPI3_CTRL0` register"]
pub struct GPSPI3_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for GPSPI3_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0080_0043;
}
