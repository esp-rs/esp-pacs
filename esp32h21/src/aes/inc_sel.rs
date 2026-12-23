#[doc = "Register `INC_SEL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INC_SEL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the Standard Incrementing Function for CTR block operation. \\\\ 0: INC<SUB>32</SUB>\\\\ 1: INC<SUB>128</SUB>\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum INC_SEL {
    #[doc = "0: Standard 32-bit counter increment function (INC32)."]
    Inc32  = 0,
    #[doc = "1: Standard 128-bit counter increment function (INC128)."]
    Inc128 = 1,
}
impl From<INC_SEL> for bool {
    #[inline(always)]
    fn from(variant: INC_SEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<INC_SEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> INC_SEL {
        match self.bits {
            false => INC_SEL::Inc32,
            true => INC_SEL::Inc128,
        }
    }
    #[doc = "Standard 32-bit counter increment function (INC32)."]
    #[inline(always)]
    pub fn is_inc32(&self) -> bool {
        *self == INC_SEL::Inc32
    }
    #[doc = "Standard 128-bit counter increment function (INC128)."]
    #[inline(always)]
    pub fn is_inc128(&self) -> bool {
        *self == INC_SEL::Inc128
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, INC_SEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Standard 32-bit counter increment function (INC32)."]
    #[inline(always)]
    pub fn inc32(self) -> &'a mut REG::W {
        self.variant(INC_SEL::Inc32)
    }
    #[doc = "Standard 128-bit counter increment function (INC128)."]
    #[inline(always)]
    pub fn inc128(self) -> &'a mut REG::W {
        self.variant(INC_SEL::Inc128)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures the Standard Incrementing Function for CTR block operation. \\\\ 0: INC<SUB>32</SUB>\\\\ 1: INC<SUB>128</SUB>\\\\"]
    #[inline(always)]
    pub fn inc_sel(&self) -> crate::BitReader<INC_SEL> {
        <crate::BitReader<INC_SEL>>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the Standard Incrementing Function for CTR block operation. \\\\ 0: INC<SUB>32</SUB>\\\\ 1: INC<SUB>128</SUB>\\\\"]
    #[inline(always)]
    pub fn inc_sel(&mut self) -> crate::BitWriter<'_, INC_SEL_SPEC, INC_SEL> {
        <crate::BitWriter<'_, INC_SEL_SPEC, INC_SEL>>::new(self, 0)
    }
}
#[doc = "`INC_SEL` register"]
pub struct INC_SEL_SPEC;
unsafe impl crate::RegisterSpec for INC_SEL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
