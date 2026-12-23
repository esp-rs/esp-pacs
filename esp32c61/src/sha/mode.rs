#[doc = "Register `MODE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MODE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA-224\\\\ 2: SHA-256\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MODE {
    #[doc = "0: SHA-1 mode."]
    Sha1   = 0,
    #[doc = "1: SHA-224 mode."]
    Sha224 = 1,
    #[doc = "2: SHA-256 mode."]
    Sha256 = 2,
}
impl From<MODE> for u8 {
    #[inline(always)]
    fn from(variant: MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for MODE {
    type Ux = u8;
}
impl crate::IsEnum for MODE {}
impl crate::FieldReader<MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<MODE> {
        match self.bits {
            0 => Some(MODE::Sha1),
            1 => Some(MODE::Sha224),
            2 => Some(MODE::Sha256),
            _ => None,
        }
    }
    #[doc = "SHA-1 mode."]
    #[inline(always)]
    pub fn is_sha1(&self) -> bool {
        *self == MODE::Sha1
    }
    #[doc = "SHA-224 mode."]
    #[inline(always)]
    pub fn is_sha224(&self) -> bool {
        *self == MODE::Sha224
    }
    #[doc = "SHA-256 mode."]
    #[inline(always)]
    pub fn is_sha256(&self) -> bool {
        *self == MODE::Sha256
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, MODE>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SHA-1 mode."]
    #[inline(always)]
    pub fn sha1(self) -> &'a mut REG::W {
        self.variant(MODE::Sha1)
    }
    #[doc = "SHA-224 mode."]
    #[inline(always)]
    pub fn sha224(self) -> &'a mut REG::W {
        self.variant(MODE::Sha224)
    }
    #[doc = "SHA-256 mode."]
    #[inline(always)]
    pub fn sha256(self) -> &'a mut REG::W {
        self.variant(MODE::Sha256)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA-224\\\\ 2: SHA-256\\\\"]
    #[inline(always)]
    pub fn mode(&self) -> crate::FieldReader<MODE> {
        <crate::FieldReader<MODE>>::new((self.bits & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA-224\\\\ 2: SHA-256\\\\"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::FieldWriter<'_, MODE_SPEC, 3, MODE> {
        <crate::FieldWriter<'_, MODE_SPEC, 3, MODE>>::new(self, 0)
    }
}
#[doc = "`MODE` register"]
pub struct MODE_SPEC;
unsafe impl crate::RegisterSpec for MODE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
