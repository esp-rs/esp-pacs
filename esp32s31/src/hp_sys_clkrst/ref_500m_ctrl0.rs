#[doc = "Register `REF_500M_CTRL0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REF_500M_CTRL0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "need_des\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SEL {
    #[doc = "0: CPLL_CLK."]
    Cpll = 0,
    #[doc = "1: MPLL_CLK."]
    Mpll = 1,
}
impl From<SEL> for bool {
    #[inline(always)]
    fn from(variant: SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SEL {
        match self.bits {
            false => SEL::Cpll,
            true => SEL::Mpll,
        }
    }
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn is_cpll(&self) -> bool {
        *self == SEL::Cpll
    }
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn is_mpll(&self) -> bool {
        *self == SEL::Mpll
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "CPLL_CLK."]
    #[inline(always)]
    pub fn cpll(self) -> &'a mut REG::W {
        self.variant(SEL::Cpll)
    }
    #[doc = "MPLL_CLK."]
    #[inline(always)]
    pub fn mpll(self) -> &'a mut REG::W {
        self.variant(SEL::Mpll)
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
    pub fn sel(&self) -> crate::BitReader<SEL> {
        <crate::BitReader<SEL>>::new((self.bits & 1) != 0)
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
    pub fn sel(&mut self) -> crate::BitWriter<'_, REF_500M_CTRL0_SPEC, SEL> {
        <crate::BitWriter<'_, REF_500M_CTRL0_SPEC, SEL>>::new(self, 0)
    }
}
#[doc = "`REF_500M_CTRL0` register"]
pub struct REF_500M_CTRL0_SPEC;
unsafe impl crate::RegisterSpec for REF_500M_CTRL0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
