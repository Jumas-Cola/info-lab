<script setup lang="ts">
// Порт resources/views/home.blade.php + components/home/*.blade.php на Vue:
// семь секций дословно из Blade (testimonials остаётся закомментированным),
// данные секций о сайте приходят props'ами из handlers/home.rs.
import { onMounted, ref } from 'vue';
import { usePage } from '@inertiajs/vue3';
import axios from 'axios';
import Toastify from 'toastify';
import AppLayout from '../layouts/AppLayout.vue';
import service01 from '../../images/service-01.png';
import service02 from '../../images/service-02.png';
import service03 from '../../images/service-03.png';
import placeholder from '../../images/placeholder.jpg';
import event01 from '../../images/event-01.jpg';
import event02 from '../../images/event-02.jpg';
import event03 from '../../images/event-03.jpg';

interface Lab {
    title: string;
    url: string;
    date: string;
    image: string;
}

interface Question {
    question: string;
    answer: string;
}

interface Fact {
    fact: string;
}

interface Face {
    name: string;
    jobTitle: string;
    github?: string | null;
    image?: string | null;
}

interface RoadmapItem {
    badge: string;
    title: string;
    date: string;
    image?: string | null;
    link: string;
}

interface HomeProps {
    latestLabs: Lab[];
    questions: Question[];
    facts: Fact[];
    faces: Face[];
    roadmapItems: RoadmapItem[];
    aboutUrl: string;
    recaptchaSiteKey: string;
}

const props = usePage<HomeProps>().props;

const name = ref('');
const email = ref('');
const message = ref('');

// Аккордеон вопросов: открыт первый (как data-bs-* в Blade, без Bootstrap JS).
const openQuestion = ref(0);

const eventImages = [event01, event02, event03];

function roadmapImage(item: RoadmapItem, index: number): string {
    return item.image ?? eventImages[index % eventImages.length];
}

// PHP Carbon::parse($date)->format('d.m.Y'); здесь — Y-m-d или как есть.
function releaseDate(value: string): string {
    const parts = value.split('-');
    if (parts.length === 3) {
        return `${parts[2]}.${parts[1]}.${parts[0]}`;
    }

    return value;
}

function openAiChat(): void {
    document.querySelector('#btnAiChat')?.dispatchEvent(new MouseEvent('click'));
}

async function recaptchaToken(): Promise<string> {
    const grecaptcha = (window as unknown as { grecaptcha?: {
        ready: (cb: () => void) => void;
        execute: (key: string, options: { action: string }) => Promise<string>;
    } }).grecaptcha;

    if (!grecaptcha) {
        return '';
    }

    return new Promise((resolve) => {
        grecaptcha.ready(() => {
            grecaptcha
                .execute(props.recaptchaSiteKey, { action: 'submit' })
                .then(resolve);
        });
    });
}

// Alpine contactUs из Blade → Vue: grecaptcha.execute + axios POST /contact-us.
async function formSubmit(): Promise<void> {
    const token = await recaptchaToken();

    const response = await axios.post('/contact-us', {
        'g-recaptcha-response': token,
        name: name.value,
        email: email.value,
        message: message.value,
    });

    if (response.data.success === true) {
        name.value = '';
        email.value = '';
        message.value = '';
        Toastify.success('Отправлено', 'Спасибо за Ваше сообщение');
    }
}

onMounted(() => {
    // Скрипт reCAPTCHA v3 грузится как в Blade (<script src=...render=siteKey>).
    const script = document.createElement('script');
    script.src = `https://www.google.com/recaptcha/api.js?render=${props.recaptchaSiteKey}`;
    script.async = true;
    document.head.appendChild(script);
});
</script>

<template>
    <AppLayout title="Инфо-Лаб — лабораторные работы по информатике">
        <!-- ***** Services Area Start ***** -->
        <div class="services section" id="services">
            <div class="container">
                <div class="row">
                    <div class="col-lg-4 col-md-6">
                        <div class="service-item">
                            <div class="icon">
                                <img :src="service01" alt="online degrees">
                            </div>
                            <div class="main-content">
                                <h4>Полезные статьи</h4>
                                <p>Полезные статьи по информатике, программированию, технологиях и т.д.</p>
                                <div class="main-button">
                                    <a href="/pages">Перейти</a>
                                </div>
                            </div>
                        </div>
                    </div>
                    <div class="col-lg-4 col-md-6">
                        <div class="service-item">
                            <div class="icon">
                                <img :src="service02" alt="short courses">
                            </div>
                            <div class="main-content">
                                <h4>Лабораторные работы</h4>
                                <p>Лабораторные работы, которые можно выполнять прямо в браузере.</p>
                                <div class="main-button">
                                    <a href="/pages/laboratornye">Перейти</a>
                                </div>
                            </div>
                        </div>
                    </div>
                    <div class="col-lg-4 col-md-6">
                        <div class="service-item">
                            <div class="icon">
                                <img :src="service03" alt="web experts">
                            </div>
                            <div class="main-content">
                                <h4>AI ассистент</h4>
                                <p>AI ассистент для помощи в обучении.</p>
                                <div class="main-button">
                                    <a class="btn-primary" role="button" @click="openAiChat">Открыть</a>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <!-- ***** Services Area End ***** -->

        <!-- ***** About Us Area Start ***** -->
        <div class="section about-us">
            <div class="container">
                <div class="row">
                    <div class="col-lg-6 offset-lg-1">
                        <div class="accordion" id="accordionQuestions">
                            <div v-for="(item, index) in props.questions" :key="index" class="accordion-item">
                                <h2 class="accordion-header" :id="`heading${index}`">
                                    <button
                                        class="accordion-button"
                                        :class="openQuestion === index ? '' : 'collapsed'"
                                        type="button"
                                        :aria-expanded="openQuestion === index ? 'true' : 'false'"
                                        :aria-controls="`collapse${index}`"
                                        @click="openQuestion = openQuestion === index ? -1 : index"
                                    >
                                        {{ item.question }}
                                    </button>
                                </h2>
                                <div
                                    :id="`collapse${index}`"
                                    class="accordion-collapse collapse"
                                    :class="openQuestion === index ? 'show' : ''"
                                    :aria-labelledby="`heading${index}`"
                                >
                                    <div class="accordion-body" v-html="item.answer"></div>
                                </div>
                            </div>
                        </div>
                    </div>
                    <div class="col-lg-5 align-self-center">
                        <div class="section-heading">
                            <h6>О сайте</h6>
                            <h2>Хотите узнать больше о нас?</h2>
                            <p>Чтобы узнать больше, посетите страницу "О нас".</p>
                            <div class="main-button">
                                <a :href="props.aboutUrl">Подробнее</a>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <!-- ***** About Us Area End ***** -->

        <!-- ***** Latest Labs Area Start ***** -->
        <section class="section courses" id="courses">
            <div class="container">
                <div class="row">
                    <div class="col-lg-12 text-center">
                        <div class="section-heading">
                            <h6>Новые</h6>
                            <h2>Лабораторные работы</h2>
                        </div>
                    </div>
                </div>
                <div class="row event_box">
                    <div
                        v-for="lab in props.latestLabs"
                        :key="lab.url"
                        class="col-lg-4 col-md-6 align-self-center mb-30 event_outer col-md-6 design"
                    >
                        <div class="events_item">
                            <div class="thumb">
                                <a :href="lab.url">
                                    <img :src="lab.image" alt="">
                                </a>
                                <span class="category">Python</span>
                                <span class="price">
                                    <h6>New</h6>
                                </span>
                            </div>
                            <div class="down-content">
                                <span class="author">{{ lab.date }}</span>
                                <h4>{{ lab.title }}</h4>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
        <!-- ***** Latest Labs Area End ***** -->

        <!-- ***** Fun Facts Area Start ***** -->
        <div class="section fun-facts">
            <div class="container">
                <div class="row">
                    <div class="col-lg-12">
                        <div class="wrapper">
                            <div class="row">
                                <div v-for="(item, index) in props.facts" :key="index" class="col-lg-3 col-md-6">
                                    <div class="counter">
                                        <h2 class="timer count-title count-number" data-to="150" data-speed="1000"></h2>
                                        <p class="count-text ">{{ item.fact }}</p>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <!-- ***** Fun Facts Area End ***** -->

        <!-- ***** Team Area Start ***** -->
        <div class="team section" id="team">
            <div class="container">
                <div class="d-flex justify-content-center">
                    <div v-for="(face, index) in props.faces" :key="index" class="ms-3 col-lg-3 col-md-6">
                        <div class="team-member">
                            <div class="main-content">
                                <img :src="face.image ?? placeholder" :alt="face.name">
                                <span class="category">{{ face.jobTitle }}</span>
                                <h4>{{ face.name }}</h4>
                                <div v-if="face.github" class="d-flex justify-content-center">
                                    <div class="social-icons row w-75">
                                        <div class="col">
                                            <a :href="face.github" target="_blank">
                                                <i class="fab fa-github"></i>
                                            </a>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <!-- ***** Team Area End ***** -->

        <!--
        <testimonials /> — секция закомментирована в home.blade.php и остаётся закомментированной.
        -->

        <!-- ***** Roadmap Area Start ***** -->
        <!-- Пустой outer-див рендерится всегда, как в Blade: @if внутри контейнера. -->
        <div class="section events" id="events">
            <div v-if="props.roadmapItems.length" class="container">
                <div class="row">
                    <div class="col-lg-12 text-center">
                        <div class="section-heading">
                            <h6>Roadmap</h6>
                            <h2>План развития проекта</h2>
                        </div>
                    </div>
                    <div>
                        <div v-for="(item, index) in props.roadmapItems" :key="index" class="col-lg-12 col-md-6">
                            <div class="item">
                                <div class="row">
                                    <div class="col-lg-3">
                                        <div class="image">
                                            <img :src="roadmapImage(item, index)" :alt="item.title">
                                        </div>
                                    </div>
                                    <div class="col-lg-9">
                                        <ul>
                                            <li>
                                                <span class="category">{{ item.badge }}</span>
                                                <h4>{{ item.title }}</h4>
                                            </li>
                                            <li v-if="item.date">
                                                <span>Дата релиза:</span>
                                                <h6>{{ releaseDate(item.date) }}</h6>
                                            </li>
                                        </ul>
                                        <a :href="item.link"><i class="fa fa-angle-right"></i></a>
                                    </div>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <!-- ***** Roadmap Area End ***** -->

        <!-- ***** Contact Area Start ***** -->
        <div class="contact-us section" id="contact">
            <div class="container">
                <div class="row">
                    <div class="col-lg-6  align-self-center">
                        <div class="section-heading">
                            <h6>Связаться с нами</h6>
                            <h2>Не стесняйтесь связаться с нами в любое время</h2>
                            <p>Если у вас есть вопросы или предложения, пожалуйста, напишите нам.</p>
                        </div>
                    </div>
                    <div class="col-lg-6">
                        <div class="contact-us-content">
                            <form id="contact-form" action="" method="post" @submit.prevent="formSubmit">
                                <div class="row">
                                    <div class="col-lg-12">
                                        <fieldset>
                                            <input type="name" name="name" id="name" placeholder="Ваше имя..."
                                                autocomplete="on" required v-model="name">
                                        </fieldset>
                                    </div>
                                    <div class="col-lg-12">
                                        <fieldset>
                                            <input type="text" name="email" id="email" pattern="[^ @]*@[^ @]*"
                                                placeholder="Ваш E-mail..." required="" v-model="email">
                                        </fieldset>
                                    </div>
                                    <div class="col-lg-12">
                                        <fieldset>
                                            <textarea name="message" id="message" placeholder="Ваше сообщение" v-model="message"></textarea>
                                        </fieldset>
                                    </div>
                                    <div class="col-lg-12">
                                        <fieldset>
                                            <button type="submit" id="form-submit" class="orange-button">Отправить
                                                сообщение</button>
                                        </fieldset>
                                    </div>
                                </div>
                            </form>
                        </div>
                    </div>
                </div>
            </div>
        </div>
        <!-- ***** Contact Area End ***** -->
    </AppLayout>
</template>