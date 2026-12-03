#[doc = "Register `FIB_SEL` reader"]
pub type R = crate::R<FIB_SEL_SPEC>;
#[doc = "Register `FIB_SEL` writer"]
pub type W = crate::W<FIB_SEL_SPEC>;
#[doc = "Field `GLITCH_RST` reader - Clear this bit to control the clock glitch reset with its software enable. While it is set, the reset keeps its analog default."]
pub type GLITCH_RST_R = crate::BitReader;
#[doc = "Field `GLITCH_RST` writer - Clear this bit to control the clock glitch reset with its software enable. While it is set, the reset keeps its analog default."]
pub type GLITCH_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BOD_RST` reader - Clear this bit to control the brownout mode1 reset with BROWN_OUT.BROWN_OUT_ANA_RST_EN. While it is set, the reset keeps its analog default."]
pub type BOD_RST_R = crate::BitReader;
#[doc = "Field `BOD_RST` writer - Clear this bit to control the brownout mode1 reset with BROWN_OUT.BROWN_OUT_ANA_RST_EN. While it is set, the reset keeps its analog default."]
pub type BOD_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SUPER_WDT_RST` reader - Clear this bit to control the super watchdog reset with SWD_CONF.SWD_BYPASS_RST. While it is set, the reset keeps its analog default."]
pub type SUPER_WDT_RST_R = crate::BitReader;
#[doc = "Field `SUPER_WDT_RST` writer - Clear this bit to control the super watchdog reset with SWD_CONF.SWD_BYPASS_RST. While it is set, the reset keeps its analog default."]
pub type SUPER_WDT_RST_W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Clear this bit to control the clock glitch reset with its software enable. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn glitch_rst(&self) -> GLITCH_RST_R {
        GLITCH_RST_R::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BROWN_OUT.BROWN_OUT_ANA_RST_EN. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&self) -> BOD_RST_R {
        BOD_RST_R::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Clear this bit to control the super watchdog reset with SWD_CONF.SWD_BYPASS_RST. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn super_wdt_rst(&self) -> SUPER_WDT_RST_R {
        SUPER_WDT_RST_R::new(((self.bits >> 2) & 1) != 0)
    }
}
#[cfg(feature = "impl-register-debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("FIB_SEL")
            .field("glitch_rst", &self.glitch_rst())
            .field("bod_rst", &self.bod_rst())
            .field("super_wdt_rst", &self.super_wdt_rst())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Clear this bit to control the clock glitch reset with its software enable. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn glitch_rst(&mut self) -> GLITCH_RST_W<'_, FIB_SEL_SPEC> {
        GLITCH_RST_W::new(self, 0)
    }
    #[doc = "Bit 1 - Clear this bit to control the brownout mode1 reset with BROWN_OUT.BROWN_OUT_ANA_RST_EN. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn bod_rst(&mut self) -> BOD_RST_W<'_, FIB_SEL_SPEC> {
        BOD_RST_W::new(self, 1)
    }
    #[doc = "Bit 2 - Clear this bit to control the super watchdog reset with SWD_CONF.SWD_BYPASS_RST. While it is set, the reset keeps its analog default."]
    #[inline(always)]
    pub fn super_wdt_rst(&mut self) -> SUPER_WDT_RST_W<'_, FIB_SEL_SPEC> {
        SUPER_WDT_RST_W::new(self, 2)
    }
}
#[doc = "rtc configure register\n\nYou can [`read`](crate::Reg::read) this register and get [`fib_sel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`fib_sel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FIB_SEL_SPEC;
impl crate::RegisterSpec for FIB_SEL_SPEC {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fib_sel::R`](R) reader structure"]
impl crate::Readable for FIB_SEL_SPEC {}
#[doc = "`write(|w| ..)` method takes [`fib_sel::W`](W) writer structure"]
impl crate::Writable for FIB_SEL_SPEC {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets FIB_SEL to value 0x07"]
impl crate::Resettable for FIB_SEL_SPEC {
    const RESET_VALUE: u32 = 0x07;
}
