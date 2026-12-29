#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Set this field to choose the huk process. 1: process huk generate mode. 0: process huk recovery mode.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MODE {
    #[doc = "0: Recover HUK from existing HUK information."]
    Recovery   = 0,
    #[doc = "1: Generate new HUK and HUK information."]
    Generation = 1,
}
impl From<MODE> for bool {
    #[inline(always)]
    fn from(variant: MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MODE {
        match self.bits {
            false => MODE::Recovery,
            true => MODE::Generation,
        }
    }
    #[doc = "Recover HUK from existing HUK information."]
    #[inline(always)]
    pub fn is_recovery(&self) -> bool {
        *self == MODE::Recovery
    }
    #[doc = "Generate new HUK and HUK information."]
    #[inline(always)]
    pub fn is_generation(&self) -> bool {
        *self == MODE::Generation
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Recover HUK from existing HUK information."]
    #[inline(always)]
    pub fn recovery(self) -> &'a mut REG::W {
        self.variant(MODE::Recovery)
    }
    #[doc = "Generate new HUK and HUK information."]
    #[inline(always)]
    pub fn generation(self) -> &'a mut REG::W {
        self.variant(MODE::Generation)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this field to choose the huk process. 1: process huk generate mode. 0: process huk recovery mode."]
    #[inline(always)]
    pub fn mode(&self) -> crate::BitReader<MODE> {
        <crate::BitReader<MODE>>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this field to choose the huk process. 1: process huk generate mode. 0: process huk recovery mode."]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::BitWriter<'_, CONF_SPEC, MODE> {
        <crate::BitWriter<'_, CONF_SPEC, MODE>>::new(self, 0)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
