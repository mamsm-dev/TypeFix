<script setup lang="ts">
const { restore } = useSite()
onMounted(restore)
</script>

<template>
  <div class="min-h-screen">
    <SiteHeader />
    <main>
      <HeroSection />
      <FeaturesSection />
      <HowSection />
      <InstallSection />
      <CompatSection />
      <PrivacySection />
    </main>
    <SiteFooter />
  </div>
</template>
