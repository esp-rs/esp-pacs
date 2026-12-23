#[doc = "Register `DT_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DT_CFG` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CLK_SEL {
    #[doc = "0: PWM group clock (PWM_clk)."]
    Group = 0,
    #[doc = "1: PWM timer clock (PT_clk)."]
    Timer = 1,
}
impl From<CLK_SEL> for bool {
    #[inline(always)]
    fn from(variant: CLK_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<CLK_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> CLK_SEL {
        match self.bits {
            false => CLK_SEL::Group,
            true => CLK_SEL::Timer,
        }
    }
    #[doc = "PWM group clock (PWM_clk)."]
    #[inline(always)]
    pub fn is_group(&self) -> bool {
        *self == CLK_SEL::Group
    }
    #[doc = "PWM timer clock (PT_clk)."]
    #[inline(always)]
    pub fn is_timer(&self) -> bool {
        *self == CLK_SEL::Timer
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, CLK_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "PWM group clock (PWM_clk)."]
    #[inline(always)]
    pub fn group(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Group)
    }
    #[doc = "PWM timer clock (PT_clk)."]
    #[inline(always)]
    pub fn timer(self) -> &'a mut REG::W {
        self.variant(CLK_SEL::Timer)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn fed_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn red_upmethod(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn deb_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn a_outswap(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn b_outswap(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn red_insel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn fed_insel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn red_outinvert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn fed_outinvert(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn a_outbypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn b_outbypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn clk_sel(&self) -> crate::BitReader<CLK_SEL> {
        <crate::BitReader<CLK_SEL>>::new(((self.bits >> 17) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn fed_upmethod(&mut self) -> crate::FieldWriter<'_, DT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, DT_CFG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7"]
    #[inline(always)]
    pub fn red_upmethod(&mut self) -> crate::FieldWriter<'_, DT_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, DT_CFG_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn deb_mode(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn a_outswap(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn b_outswap(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn red_insel(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn fed_insel(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn red_outinvert(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn fed_outinvert(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn a_outbypass(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn b_outbypass(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC> {
        <crate::BitWriter<'_, DT_CFG_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn clk_sel(&mut self) -> crate::BitWriter<'_, DT_CFG_SPEC, CLK_SEL> {
        <crate::BitWriter<'_, DT_CFG_SPEC, CLK_SEL>>::new(self, 17)
    }
}
#[doc = "`DT_CFG` register"]
pub struct DT_CFG_SPEC;
unsafe impl crate::RegisterSpec for DT_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_8000;
}
