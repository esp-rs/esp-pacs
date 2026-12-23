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
#[doc = "Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA-224\\\\ 2: SHA-256\\\\ 3: SHA2-384\\\\ 4: SHA2-512\\\\ 5: SHA2-512/224\\\\ 6: SHA2-512/256\\\\ 7: SHA2-512/t\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum MODE {
    #[doc = "0: SHA-1."]
    Sha1       = 0,
    #[doc = "1: SHA-224."]
    Sha224     = 1,
    #[doc = "2: SHA-256."]
    Sha256     = 2,
    #[doc = "3: SHA-384."]
    Sha384     = 3,
    #[doc = "4: SHA-512."]
    Sha512     = 4,
    #[doc = "5: SHA-512/224."]
    Sha512_224 = 5,
    #[doc = "6: SHA-512/256."]
    Sha512_256 = 6,
    #[doc = "7: SHA-512/t."]
    Sha512t    = 7,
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
    pub const fn variant(&self) -> MODE {
        match self.bits {
            0 => MODE::Sha1,
            1 => MODE::Sha224,
            2 => MODE::Sha256,
            3 => MODE::Sha384,
            4 => MODE::Sha512,
            5 => MODE::Sha512_224,
            6 => MODE::Sha512_256,
            7 => MODE::Sha512t,
            _ => unreachable!(),
        }
    }
    #[doc = "SHA-1."]
    #[inline(always)]
    pub fn is_sha1(&self) -> bool {
        *self == MODE::Sha1
    }
    #[doc = "SHA-224."]
    #[inline(always)]
    pub fn is_sha224(&self) -> bool {
        *self == MODE::Sha224
    }
    #[doc = "SHA-256."]
    #[inline(always)]
    pub fn is_sha256(&self) -> bool {
        *self == MODE::Sha256
    }
    #[doc = "SHA-384."]
    #[inline(always)]
    pub fn is_sha384(&self) -> bool {
        *self == MODE::Sha384
    }
    #[doc = "SHA-512."]
    #[inline(always)]
    pub fn is_sha512(&self) -> bool {
        *self == MODE::Sha512
    }
    #[doc = "SHA-512/224."]
    #[inline(always)]
    pub fn is_sha512_224(&self) -> bool {
        *self == MODE::Sha512_224
    }
    #[doc = "SHA-512/256."]
    #[inline(always)]
    pub fn is_sha512_256(&self) -> bool {
        *self == MODE::Sha512_256
    }
    #[doc = "SHA-512/t."]
    #[inline(always)]
    pub fn is_sha512t(&self) -> bool {
        *self == MODE::Sha512t
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 3, MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "SHA-1."]
    #[inline(always)]
    pub fn sha1(self) -> &'a mut REG::W {
        self.variant(MODE::Sha1)
    }
    #[doc = "SHA-224."]
    #[inline(always)]
    pub fn sha224(self) -> &'a mut REG::W {
        self.variant(MODE::Sha224)
    }
    #[doc = "SHA-256."]
    #[inline(always)]
    pub fn sha256(self) -> &'a mut REG::W {
        self.variant(MODE::Sha256)
    }
    #[doc = "SHA-384."]
    #[inline(always)]
    pub fn sha384(self) -> &'a mut REG::W {
        self.variant(MODE::Sha384)
    }
    #[doc = "SHA-512."]
    #[inline(always)]
    pub fn sha512(self) -> &'a mut REG::W {
        self.variant(MODE::Sha512)
    }
    #[doc = "SHA-512/224."]
    #[inline(always)]
    pub fn sha512_224(self) -> &'a mut REG::W {
        self.variant(MODE::Sha512_224)
    }
    #[doc = "SHA-512/256."]
    #[inline(always)]
    pub fn sha512_256(self) -> &'a mut REG::W {
        self.variant(MODE::Sha512_256)
    }
    #[doc = "SHA-512/t."]
    #[inline(always)]
    pub fn sha512t(self) -> &'a mut REG::W {
        self.variant(MODE::Sha512t)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA-224\\\\ 2: SHA-256\\\\ 3: SHA2-384\\\\ 4: SHA2-512\\\\ 5: SHA2-512/224\\\\ 6: SHA2-512/256\\\\ 7: SHA2-512/t\\\\"]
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
    #[doc = "Bits 0:2 - Configures the SHA algorithm. \\\\ 0: SHA-1\\\\ 1: SHA-224\\\\ 2: SHA-256\\\\ 3: SHA2-384\\\\ 4: SHA2-512\\\\ 5: SHA2-512/224\\\\ 6: SHA2-512/256\\\\ 7: SHA2-512/t\\\\"]
    #[inline(always)]
    pub fn mode(&mut self) -> crate::FieldWriter<'_, MODE_SPEC, 3, MODE, crate::Safe> {
        <crate::FieldWriter<'_, MODE_SPEC, 3, MODE, crate::Safe>>::new(self, 0)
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
