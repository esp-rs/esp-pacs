#[doc = "Register `PAD_COMP_CONFIG_0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PAD_COMP_CONFIG_0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the reference voltage for analog PAD voltage comparater.. \\\\ 0: Reference voltage is the internal reference voltage, meanwhile GPIO8 PAD can be used as a regular GPIO\\\\ 1: Reference voltage is the voltage on the GPIO8 PAD\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MODE_COMP_0 {
    #[doc = "0: Internal reference voltage."]
    Internal = 0,
    #[doc = "1: External reference voltage."]
    External = 1,
}
impl From<MODE_COMP_0> for bool {
    #[inline(always)]
    fn from(variant: MODE_COMP_0) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MODE_COMP_0> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MODE_COMP_0 {
        match self.bits {
            false => MODE_COMP_0::Internal,
            true => MODE_COMP_0::External,
        }
    }
    #[doc = "Internal reference voltage."]
    #[inline(always)]
    pub fn is_internal(&self) -> bool {
        *self == MODE_COMP_0::Internal
    }
    #[doc = "External reference voltage."]
    #[inline(always)]
    pub fn is_external(&self) -> bool {
        *self == MODE_COMP_0::External
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MODE_COMP_0>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Internal reference voltage."]
    #[inline(always)]
    pub fn internal(self) -> &'a mut REG::W {
        self.variant(MODE_COMP_0::Internal)
    }
    #[doc = "External reference voltage."]
    #[inline(always)]
    pub fn external(self) -> &'a mut REG::W {
        self.variant(MODE_COMP_0::External)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures whether to enable the function of analog PAD voltage comparator.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn xpd_comp_0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Configures the reference voltage for analog PAD voltage comparater.. \\\\ 0: Reference voltage is the internal reference voltage, meanwhile GPIO8 PAD can be used as a regular GPIO\\\\ 1: Reference voltage is the voltage on the GPIO8 PAD\\\\"]
    #[inline(always)]
    pub fn mode_comp_0(&self) -> crate::BitReader<MODE_COMP_0> {
        <crate::BitReader<MODE_COMP_0>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:4 - Configures the internal reference voltage for analog PAD voltage coparator. \\\\ 0: Internal reference voltage is 0 * VDDPST1\\\\ 1: Internal reference voltage is 0.1 * VDDPST1\\\\ …...\\\\ 6: Internal reference voltage is 0.6 * VDDPST1\\\\ 7: Internal reference voltage is 0.7 * VDDPST1\\\\"]
    #[inline(always)]
    pub fn dref_comp_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to enable the function of analog PAD voltage comparator.\\\\ 0: Disable\\\\ 1: Enable\\\\"]
    #[inline(always)]
    pub fn xpd_comp_0(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Configures the reference voltage for analog PAD voltage comparater.. \\\\ 0: Reference voltage is the internal reference voltage, meanwhile GPIO8 PAD can be used as a regular GPIO\\\\ 1: Reference voltage is the voltage on the GPIO8 PAD\\\\"]
    #[inline(always)]
    pub fn mode_comp_0(&mut self) -> crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC, MODE_COMP_0> {
        <crate::BitWriter<'_, PAD_COMP_CONFIG_0_SPEC, MODE_COMP_0>>::new(self, 1)
    }
    #[doc = "Bits 2:4 - Configures the internal reference voltage for analog PAD voltage coparator. \\\\ 0: Internal reference voltage is 0 * VDDPST1\\\\ 1: Internal reference voltage is 0.1 * VDDPST1\\\\ …...\\\\ 6: Internal reference voltage is 0.6 * VDDPST1\\\\ 7: Internal reference voltage is 0.7 * VDDPST1\\\\"]
    #[inline(always)]
    pub fn dref_comp_0(&mut self) -> crate::FieldWriter<'_, PAD_COMP_CONFIG_0_SPEC, 3> {
        <crate::FieldWriter<'_, PAD_COMP_CONFIG_0_SPEC, 3>>::new(self, 2)
    }
}
#[doc = "`PAD_COMP_CONFIG_0` register"]
pub struct PAD_COMP_CONFIG_0_SPEC;
unsafe impl crate::RegisterSpec for PAD_COMP_CONFIG_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
